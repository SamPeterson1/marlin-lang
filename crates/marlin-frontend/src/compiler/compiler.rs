// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Lowers the HIR to MIR.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use std::collections::HashMap;

use chumsky::span::SimpleSpanned;

use crate::ast::BasicType;
use crate::ast::BinaryOperator;
use crate::ast::UnaryOperator;
use crate::compiler::CompilerContext;
use crate::compiler::mir;
use crate::compiler::mir::BlockTerminator;
use crate::compiler::mir::BranchInstruction;
use crate::compiler::mir::JumpInstruction;
use crate::compiler::mir::MirBlockBuilder;
use crate::compiler::mir::MirBlockId;
use crate::compiler::mir::MirFunctionBuilder;
use crate::compiler::mir::MirLValueId;
use crate::compiler::mir::MirRValueId;
use crate::compiler::types::Ty;
use crate::hir;
use crate::hir::AssignmentExpr;
use crate::hir::BinaryExpr;
use crate::hir::BlockExpr;
use crate::hir::CallExpr;
use crate::hir::CastExpr;
use crate::hir::DeclarationStatement;
use crate::hir::FieldExpr;
use crate::hir::FnItem;
use crate::hir::IfExpr;
use crate::hir::IndexExpr;
use crate::hir::LValue;
use crate::hir::LValueKind;
use crate::hir::LoopExpr;
use crate::hir::Program;
use crate::hir::ProgramItem;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::ResultStatement;
use crate::hir::Statement;
use crate::hir::UnaryExpr;
use crate::hir::VarId;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Lowers a program to MIR.
pub struct Compiler<'ctx> {
    ctx: CompilerContext<'ctx>,
}

/// Lowers the body of one function to MIR.
struct FnCompiler<'ctx> {
    ctx: &'ctx CompilerContext<'ctx>,
    fn_builder: MirFunctionBuilder<'ctx>,
    vars: HashMap<VarId, MirLValueId>,
    /// For each block that a `result` can exit, innermost last: where its value is stored, and the MIR
    /// block to jump to.
    exits: Vec<(MirLValueId, MirBlockId)>,
}

/// A builder with no chained blocks, which is what every `compile_*` function takes and returns.
type BlockBuilder<'ctx> = MirBlockBuilder<'ctx, ()>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Compiler<'_> {
    /// Lowers a program to MIR, which is added to the context.
    ///
    /// # Arguments
    /// - `program`: the program.
    /// - `ctx`: the context that the program was resolved with.
    ///
    /// # Examples
    /// ```ignore
    /// let hir = HirResolver::resolve(program, ctx)?;
    /// Compiler::compile(&hir, ctx);
    /// let main = &ctx.mir_context.fns()["main"];
    /// ```
    pub fn compile<'ctx>(program: &Program, ctx: CompilerContext<'ctx>) {
        let compiler = Compiler::<'ctx> { ctx };
        compiler.compile_program(program);
    }
}

impl Compiler<'_> {
    /// Lowers every item of a program.
    ///
    /// # Arguments
    /// - `program`: the program.
    fn compile_program(&self, program: &Program) {
        for item in &program.items {
            self.compile_item(item);
        }
    }

    /// Lowers a top-level item.
    ///
    /// # Arguments
    /// - `item`: the item.
    fn compile_item(&self, item: &ProgramItem) {
        match item {
            ProgramItem::Fn(fn_item) => self.compile_fn(fn_item),
        }
    }

    /// Lowers a function.
    ///
    /// # Arguments
    /// - `fn_item`: the function.
    fn compile_fn(&self, fn_item: &FnItem) {
        let ret_ty = fn_item.ret_ty.inner;
        let (fn_builder, builder) = self.ctx.mir_context.start_fn(ret_ty);

        let mut compiler = FnCompiler {
            ctx: &self.ctx,
            fn_builder,
            vars: HashMap::new(),
            exits: vec![],
        };

        for (_, ty, id) in &fn_item.args {
            let arg = compiler.fn_builder.build_arg(ty.inner);
            compiler.vars.insert(*id, arg);
        }

        let (builder, body_val) = compiler.compile_block(builder, &fn_item.body, ret_ty);
        compiler
            .fn_builder
            .finish(fn_item.name.inner.clone(), builder, body_val);
    }
}

impl<'ctx> FnCompiler<'ctx> {
    /// Lowers a block.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `block`: the block.
    /// - `ty`: the type that the block yields.
    ///
    /// # Returns
    /// The builder, and the value that the block yields.
    fn compile_block(
        &mut self,
        builder: BlockBuilder<'ctx>,
        block: &BlockExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let exit_val = self.fn_builder.build_variable(ty);
        let mut builder = self.compile_block_into(builder, block, exit_val, None);
        let result = builder.build_load(exit_val);
        (builder, result)
    }

    /// Lowers a block, and stores the value it yields.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `block`: the block.
    /// - `exit_val`: where to store the value.
    /// - `exit_dest`: where a `result` jumps to, or `None` for right after the block.
    ///
    /// # Returns
    /// The builder, right after the block. That is where the end of the block goes, even if `exit_dest` is
    /// somewhere else.
    fn compile_block_into(
        &mut self,
        builder: BlockBuilder<'ctx>,
        block: &BlockExpr,
        exit_val: MirLValueId,
        exit_dest: Option<MirBlockId>,
    ) -> BlockBuilder<'ctx> {
        let (builder, next) = builder.chain();

        self.exits
            .push((exit_val, exit_dest.unwrap_or(next)));

        let (builder, terminator) = builder.with_inner(|mut builder| {
            for statement in &block.statements {
                builder = self.compile_statement(builder, &statement.inner);
            }

            match &block.result {
                Some(result) => self.compile_result(builder, result),
                None => (builder, BlockTerminator::jump(next)),
            }
        });

        self.exits.pop().unwrap();

        builder.finish(terminator)
    }

    /// Lowers a statement.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `statement`: the statement.
    fn compile_statement(
        &mut self,
        builder: BlockBuilder<'ctx>,
        statement: &Statement,
    ) -> BlockBuilder<'ctx> {
        match statement {
            Statement::Declaration(declaration) => self.compile_declaration(builder, declaration),
            Statement::Expr(expr) => self.compile_rvalue(builder, expr).0,
        }
    }

    /// Lowers a declaration.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `declaration`: the declaration.
    fn compile_declaration(
        &mut self,
        builder: BlockBuilder<'ctx>,
        declaration: &DeclarationStatement,
    ) -> BlockBuilder<'ctx> {
        let var = self
            .fn_builder
            .build_variable(declaration.declaration_type.inner);
        self.vars.insert(declaration.id, var);

        let Some(expr) = &declaration.expr else {
            return builder;
        };

        let (mut builder, value) = self.compile_rvalue(builder, expr);
        builder.build_store(var, value);
        builder
    }

    /// Lowers a `result`: stores its value for the block that it exits.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `result`: the `result`.
    ///
    /// # Returns
    /// The builder, and the terminator that exits the block.
    fn compile_result(
        &mut self,
        builder: BlockBuilder<'ctx>,
        result: &ResultStatement,
    ) -> (BlockBuilder<'ctx>, BlockTerminator) {
        let (exit_val, exit_dest) = self.exits[self.exits.len() - (result.depth + 1)];

        let (mut builder, value) = self.compile_rvalue(builder, &result.expr);
        builder.build_store(exit_val, value);
        (builder, BlockTerminator::jump(exit_dest))
    }

    /// Lowers an lvalue, without reading it.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `lvalue`: the lvalue.
    fn compile_lvalue(
        &mut self,
        builder: BlockBuilder<'ctx>,
        lvalue: &LValue,
    ) -> (BlockBuilder<'ctx>, MirLValueId) {
        match &lvalue.kind {
            LValueKind::Var(var) => (builder, self.vars[&var.id]),
            LValueKind::Deref(pointer) => {
                let (mut builder, pointer) = self.compile_rvalue(builder, pointer);
                let result = builder.build_deref(pointer);
                (builder, result)
            }
            LValueKind::Index(index) => self.compile_index(builder, index, lvalue.ty),
            LValueKind::Assign(assignment) => self.compile_assignment(builder, assignment),
            LValueKind::Field(field) => self.compile_field(builder, field, lvalue.ty),
        }
    }

    fn compile_field(
        &mut self,
        builder: BlockBuilder<'ctx>,
        field: &FieldExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirLValueId) {
        let (mut builder, value) = self.compile_lvalue(builder, &field.expr.inner);
        let result = builder.build_field(value, field.field_name.inner.clone(), ty);
        (builder, result)
    }

    /// Lowers an rvalue.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `rvalue`: the rvalue.
    fn compile_rvalue(
        &mut self,
        builder: BlockBuilder<'ctx>,
        rvalue: &RValue,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let ty = rvalue.ty;
        match &rvalue.kind {
            RValueKind::Load(lvalue) => {
                let (mut builder, lvalue) = self.compile_lvalue(builder, lvalue);
                let result = builder.build_load(lvalue);
                (builder, result)
            }
            RValueKind::AddressOf(lvalue) => {
                let (mut builder, lvalue) = self.compile_lvalue(builder, lvalue);
                let result = builder.build_address_of(lvalue, ty);
                (builder, result)
            }
            RValueKind::Literal(literal) => self.compile_literal(builder, literal, rvalue.ty),
            RValueKind::Binary(binary) => self.compile_binary(builder, binary, ty),
            RValueKind::Unary(unary) => self.compile_unary(builder, unary),
            RValueKind::Cast(cast) => self.compile_cast(builder, cast),
            RValueKind::Call(call) => self.compile_call(builder, call, ty),
            RValueKind::Block(block) => self.compile_block(builder, block, ty),
            RValueKind::If(if_expr) => self.compile_if(builder, if_expr, ty),
            RValueKind::Loop(loop_expr) => self.compile_loop(builder, loop_expr, ty),
        }
    }

    fn compile_literal(
        &mut self,
        mut builder: BlockBuilder<'ctx>,
        literal: &hir::Literal,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let value = match literal {
            hir::Literal::Bool(b) => mir::Literal::Bool(*b),
            hir::Literal::Float(f, suffix) => mir::Literal::Float(*f, *suffix),
            hir::Literal::Int(i, suffix) => mir::Literal::Int(*i, *suffix),
            hir::Literal::String(s) => mir::Literal::String(s.clone()),
            hir::Literal::Struct(struct_literal) => {
                let mut fields = vec![];
                for (field_name, rvalue) in &struct_literal.fields {
                    let (b, rvalue) = self.compile_rvalue(builder, &rvalue);
                    builder = b;
                    fields.push((field_name.inner.clone(), rvalue));
                }

                mir::Literal::Struct(mir::StructLiteral { fields })
            }
        };

        let literal = builder.build_constant(value, ty);

        (builder, literal)
    }

    /// Lowers a binary expression.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `binary_expr`: the binary expression.
    /// - `ty`: its type.
    fn compile_binary(
        &mut self,
        builder: BlockBuilder<'ctx>,
        binary_expr: &BinaryExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        /*
        left:
            left block
            br short right
        short:
            result = blah
            jump merge
        right:
            result = left op right
            jump merge
        merge


        */

        let (builder, merge_block) = builder.chain();
        let (builder, right_block) = builder.chain();
        let (builder, short_block) = builder.chain();

        let result_slot = self.fn_builder.build_variable(ty);

        let (mut builder, left) =
            builder.with_inner(|builder| self.compile_rvalue(builder, &binary_expr.left));

        let short_circuit_condition = match &binary_expr.operator.inner {
            BinaryOperator::And => builder.build_unary(left, mir::UnaryOperator::Not),
            BinaryOperator::Or => left,
            _ => builder.build_constant(
                mir::Literal::Bool(false),
                self.ctx
                    .type_arena
                    .basic(BasicType::Boolean),
            ),
        };

        let mut builder = builder.finish(BlockTerminator::Branch(BranchInstruction {
            condition: short_circuit_condition,
            then: short_block,
            otherwise: right_block,
        }));

        builder.build_store(result_slot, left);
        let builder = builder.finish(BlockTerminator::Jump(JumpInstruction { dest: merge_block }));

        let (mut builder, right) =
            builder.with_inner(|builder| self.compile_rvalue(builder, &binary_expr.right));

        let result = builder.build_binary(
            left,
            right,
            match &binary_expr.operator.inner {
                BinaryOperator::Plus => mir::BinaryOperator::Add,
                BinaryOperator::Minus => mir::BinaryOperator::Sub,
                BinaryOperator::Times => mir::BinaryOperator::Mul,
                BinaryOperator::Divide => mir::BinaryOperator::Div,
                BinaryOperator::Modulo => mir::BinaryOperator::Rem,
                BinaryOperator::Greater => mir::BinaryOperator::Gt,
                BinaryOperator::GreaterEqual => mir::BinaryOperator::Ge,
                BinaryOperator::Less => mir::BinaryOperator::Lt,
                BinaryOperator::LessEqual => mir::BinaryOperator::Le,
                BinaryOperator::Equal => mir::BinaryOperator::Eq,
                BinaryOperator::NotEqual => mir::BinaryOperator::Ne,
                BinaryOperator::And | BinaryOperator::BitwiseAnd => mir::BinaryOperator::BitAnd,
                BinaryOperator::Or | BinaryOperator::BitwiseOr => mir::BinaryOperator::BitOr,
                BinaryOperator::BitwiseXor => mir::BinaryOperator::BitXor,
                BinaryOperator::LeftShift => mir::BinaryOperator::Shl,
                BinaryOperator::RightShift => mir::BinaryOperator::Shr,
            },
            ty,
        );
        builder.build_store(result_slot, result);
        let mut builder =
            builder.finish(BlockTerminator::Jump(JumpInstruction { dest: merge_block }));

        let result_value = builder.build_load(result_slot);
        (builder, result_value)
    }

    /// Lowers a unary expression.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `unary_expr`: the unary expression.
    fn compile_unary(
        &mut self,
        builder: BlockBuilder<'ctx>,
        unary_expr: &UnaryExpr,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let (mut builder, operand) = self.compile_rvalue(builder, &unary_expr.expr);
        let operator = match unary_expr.operator.inner {
            UnaryOperator::Not | UnaryOperator::BitwiseNot => mir::UnaryOperator::Not,
            UnaryOperator::Negative => mir::UnaryOperator::Neg,
        };
        let result = builder.build_unary(operand, operator);
        (builder, result)
    }

    /// Lowers a cast.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `cast_expr`: the cast.
    fn compile_cast(
        &mut self,
        builder: BlockBuilder<'ctx>,
        cast_expr: &CastExpr,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let (mut builder, operand) = self.compile_rvalue(builder, &cast_expr.expr);
        let result = builder.build_cast(operand, cast_expr.cast_ty.inner);
        (builder, result)
    }

    /// Lowers an index expression, without reading the element.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `index_expr`: the index expression.
    /// - `ty`: the type of the element.
    fn compile_index(
        &mut self,
        builder: BlockBuilder<'ctx>,
        index_expr: &IndexExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirLValueId) {
        let (builder, base) = self.compile_lvalue(builder, &index_expr.base);
        let (mut builder, index) = self.compile_rvalue(builder, &index_expr.index);
        let result = builder.build_index(base, index, ty);
        (builder, result)
    }

    /// Lowers an assignment.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `assignment_expr`: the assignment.
    ///
    /// # Returns
    /// The builder, and the lvalue assigned to.
    fn compile_assignment(
        &mut self,
        builder: BlockBuilder<'ctx>,
        assignment_expr: &AssignmentExpr,
    ) -> (BlockBuilder<'ctx>, MirLValueId) {
        let (builder, assignee) = self.compile_lvalue(builder, &assignment_expr.assignee);
        let (mut builder, value) = self.compile_rvalue(builder, &assignment_expr.expr);
        builder.build_store(assignee, value);
        (builder, assignee)
    }

    /// Lowers a loop.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `loop_expr`: the loop.
    /// - `ty`: the type that it yields.
    fn compile_loop(
        &mut self,
        builder: BlockBuilder<'ctx>,
        loop_expr: &LoopExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let exit_val = self.fn_builder.build_variable(ty);

        // chained in reverse: the last one is built first
        let (builder, merge_block) = builder.chain();
        let (builder, else_block) = builder.chain();
        let (builder, loop_body_block) = builder.chain();
        let (builder, condition_block) = builder.chain();

        let builder = builder.finish(BlockTerminator::jump(condition_block));

        // condition
        let (builder, terminator) = if let Some(condition) = &loop_expr.condition {
            let (builder, condition_val) =
                builder.with_inner(|builder| self.compile_rvalue(builder, condition));
            (
                builder,
                BlockTerminator::branch(condition_val, loop_body_block, else_block),
            )
        } else {
            (builder, BlockTerminator::jump(loop_body_block))
        };
        let builder = builder.finish(terminator);

        // loop body
        let (builder, ()) = builder.with_inner(|builder| {
            let builder =
                self.compile_block_into(builder, &loop_expr.body, exit_val, Some(merge_block));
            (builder, ())
        });
        let builder = builder.finish(BlockTerminator::jump(condition_block));

        // else
        let builder = self.compile_else(builder, &loop_expr.otherwise, exit_val);
        let mut builder = builder.finish(BlockTerminator::jump(merge_block));

        // merge
        let result = builder.build_load(exit_val);
        (builder, result)
    }

    /// Lowers an if expression.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `if_expr`: the if expression.
    /// - `ty`: the type that it yields.
    fn compile_if(
        &mut self,
        builder: BlockBuilder<'ctx>,
        if_expr: &IfExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let result_slot = self.fn_builder.build_variable(ty);

        let (mut builder, merge_block) = builder.chain();

        for branch in &if_expr.branches {
            // chained in reverse: the last one is built first
            let (branch_builder, else_block) = builder.chain();
            let (branch_builder, then_block) = branch_builder.chain();

            let (branch_builder, condition_val) = branch_builder
                .with_inner(|builder| self.compile_rvalue(builder, &branch.condition));
            let branch_builder = branch_builder.finish(BlockTerminator::branch(
                condition_val,
                then_block,
                else_block,
            ));

            // then
            let (branch_builder, ()) = branch_builder.with_inner(|builder| {
                let builder = self.compile_block_into(builder, &branch.body, result_slot, None);
                (builder, ())
            });

            // the next branch is built in `else_block`
            builder = branch_builder.finish(BlockTerminator::jump(merge_block));
        }

        let builder = self.compile_else(builder, &if_expr.otherwise, result_slot);
        let mut builder = builder.finish(BlockTerminator::jump(merge_block));

        // merge
        let result = builder.build_load(result_slot);
        (builder, result)
    }

    /// Lowers the `else` of an `if` or a `while`, if it has one.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `otherwise`: the `else` block.
    /// - `exit_val`: where to store the value it yields.
    fn compile_else<T>(
        &mut self,
        builder: MirBlockBuilder<'ctx, T>,
        otherwise: &Option<SimpleSpanned<BlockExpr, Position>>,
        exit_val: MirLValueId,
    ) -> MirBlockBuilder<'ctx, T> {
        let Some(otherwise) = otherwise else {
            return builder;
        };
        let (builder, ()) = builder.with_inner(|builder| {
            let builder = self.compile_block_into(builder, otherwise, exit_val, None);
            (builder, ())
        });
        builder
    }

    /// Lowers a call.
    ///
    /// # Arguments
    /// - `builder`: the builder.
    /// - `call_expr`: the call.
    /// - `ty`: the function's return type.
    fn compile_call(
        &mut self,
        mut builder: BlockBuilder<'ctx>,
        call_expr: &CallExpr,
        ty: Ty,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let mut args = vec![];

        for arg_expr in &call_expr.args {
            let (arg_builder, arg) = self.compile_rvalue(builder, arg_expr);
            builder = arg_builder;
            args.push(arg);
        }

        let result = builder.build_call(call_expr.fn_name.inner.clone(), args, ty);
        (builder, result)
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
