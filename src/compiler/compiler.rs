// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Lowers the syntax tree to MIR.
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

use slog::Value;
use vec1::Vec1;

use crate::ast::AssignmentExpr;
use crate::ast::BasicType;
use crate::ast::BinaryExpr;
use crate::ast::BinaryOperator;
use crate::ast::BlockExpr;
use crate::ast::CallExpr;
use crate::ast::CastExpr;
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::FnItem;
use crate::ast::IfExpr;
use crate::ast::IndexExpr;
use crate::ast::Literal;
use crate::ast::LiteralExpr;
use crate::ast::LoopExpr;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::ResultStatement;
use crate::ast::Statement;
use crate::ast::UnaryExpr;
use crate::ast::UnaryOperator;
use crate::ast::VarExpr;
use crate::ast::VarId;
use crate::compiler::CompilerContext;
use crate::compiler::mir;
use crate::compiler::mir::BlockTerminator;
use crate::compiler::mir::BranchInstruction;
use crate::compiler::mir::CallInstruction;
use crate::compiler::mir::Instruction;
use crate::compiler::mir::JumpInstruction;
use crate::compiler::mir::MirBlockBuilder;
use crate::compiler::mir::MirBlockId;
use crate::compiler::mir::MirContext;
use crate::compiler::mir::MirFunction;
use crate::compiler::mir::MirFunctionBuilder;
use crate::compiler::mir::MirLValueId;
use crate::compiler::mir::MirRValueId;
use crate::compiler::mir::MirValue;
use crate::compiler::resolver::Ty;
use crate::compiler::resolver::TypeArena;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub struct Compiler<'ctx> {
    ctx: CompilerContext<'ctx>,
}

#[derive(Clone, Copy)]
enum ExitKind {
    LValue,
    RValue,
}

/// Lowers the body of one function to MIR.
struct FnCompiler<'ctx> {
    ctx: &'ctx CompilerContext<'ctx>,
    fn_builder: MirFunctionBuilder<'ctx>,
    vars: HashMap<VarId, MirLValueId>,
    exits: Vec<(MirLValueId, MirBlockId, ExitKind)>,
}

/// A builder with no chained blocks, which is what every `compile_*` function takes and returns.
type BlockBuilder<'ctx> = MirBlockBuilder<'ctx, ()>;

struct LValue;
struct RValue;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

trait ValueCategory {
    type MirValue: Copy;
    const EXIT_KIND: ExitKind;

    fn from_lvalue(builder: &mut BlockBuilder, lvalue: MirLValueId) -> Self::MirValue;

    fn from_rvalue(value: MirRValueId) -> Self::MirValue;

    fn to_rvalue(builder: &mut BlockBuilder, value: Self::MirValue) -> MirRValueId;

    fn block_slot_type(ty: Ty, arena: &TypeArena) -> Ty;

    fn block_result(builder: &mut BlockBuilder, rvalue: MirRValueId) -> Self::MirValue;
}

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl ValueCategory for LValue {
    type MirValue = MirLValueId;
    const EXIT_KIND: ExitKind = ExitKind::LValue;

    fn from_lvalue(_builder: &mut BlockBuilder, lvalue: MirLValueId) -> MirLValueId {
        lvalue
    }

    fn from_rvalue(value: MirRValueId) -> MirLValueId {
        unreachable!("the type checker only allows lvalues here")
    }

    fn to_rvalue(builder: &mut BlockBuilder, value: MirLValueId) -> MirRValueId {
        builder.build_load(value)
    }

    fn block_slot_type(ty: Ty, arena: &TypeArena) -> Ty {
        arena.ptr(ty)
    }

    fn block_result(builder: &mut BlockBuilder, rvalue: MirRValueId) -> MirLValueId {
        builder.build_deref(rvalue)
    }
}

impl ValueCategory for RValue {
    type MirValue = MirRValueId;
    const EXIT_KIND: ExitKind = ExitKind::RValue;

    fn from_lvalue(builder: &mut BlockBuilder, lvalue: MirLValueId) -> MirRValueId {
        builder.build_load(lvalue)
    }

    fn from_rvalue(value: MirRValueId) -> MirRValueId {
        value
    }

    fn to_rvalue(builder: &mut BlockBuilder, value: MirRValueId) -> MirRValueId {
        value
    }

    fn block_slot_type(ty: Ty, arena: &TypeArena) -> Ty {
        ty
    }

    fn block_result(_builder: &mut BlockBuilder, rvalue: MirRValueId) -> MirRValueId {
        rvalue
    }
}

impl Compiler<'_> {
    pub fn compile<'ctx>(program: &mut Program, ctx: CompilerContext<'ctx>) {
        let compiler = Compiler::<'ctx> { ctx };
        compiler.compile_program(program);
    }
}

impl Compiler<'_> {
    fn compile_program(&self, program: &mut Program) {
        for item in &mut program.items {
            self.compile_item(item);
        }
    }

    fn compile_item(&self, item: &mut ProgramItem) {
        match item {
            ProgramItem::Fn(fn_item) => self.compile_fn(fn_item),
        }
    }

    fn compile_fn(&self, fn_item: &mut FnItem) {
        let ret_ty = self
            .ctx
            .type_arena
            .resolve_type(&fn_item.ret_ty);
        let (fn_builder, builder) = self.ctx.mir_context.start_fn(ret_ty);

        let mut compiler = FnCompiler {
            ctx: &self.ctx,
            fn_builder,
            vars: HashMap::new(),
            exits: vec![],
        };

        for (_, arg_id, arg_ty) in &fn_item.args {
            let ty = self
                .ctx
                .type_arena
                .resolve_type(&arg_ty.inner);
            let arg = compiler.fn_builder.build_arg(ty);
            compiler
                .vars
                .insert(arg_id.unwrap(), arg);
        }

        let (builder, body_val) =
            compiler.compile_block::<RValue>(builder, &mut fn_item.body.inner);
        compiler
            .fn_builder
            .finish(fn_item.name.inner.clone(), builder, body_val);
    }
}

impl<'ctx> FnCompiler<'ctx> {
    fn compile_block<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        block: &mut BlockExpr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        let block_slot_ty = T::block_slot_type(block.ty.unwrap(), self.ctx.type_arena);
        let exit_val = self
            .fn_builder
            .build_variable(block_slot_ty);

        let (mut builder, ()) = self.compile_block_2::<T>(builder, block, exit_val, None);

        let result_rvalue = builder.build_load(exit_val);
        let result = T::block_result(&mut builder, result_rvalue);
        (builder, result)
    }

    fn compile_block_2<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        block: &mut BlockExpr,
        exit_val: MirLValueId,
        exit_dest: Option<MirBlockId>,
    ) -> (BlockBuilder<'ctx>, ()) {
        let (builder, next) = builder.chain();

        self.exits
            .push((exit_val, exit_dest.unwrap_or(next), T::EXIT_KIND));

        let (builder, terminator) = builder.with_inner(|mut builder| {
            let mut terminator = None;

            for statement in &mut block.statements {
                if terminator.is_some() {
                    panic!("Dead code in block after result statement");
                }

                match &mut statement.inner {
                    Statement::Declaration(declaration) => {
                        (builder, ()) = self.compile_declaration(builder, declaration);
                    }
                    Statement::Empty => {}
                    Statement::Expr(expr) => {
                        (builder, _) = self.compile_expr::<RValue>(builder, expr);
                    }
                    Statement::Result(result) => {
                        let (result_builder, exit) = self.compile_result(builder, result);
                        builder = result_builder;
                        terminator = Some(exit);
                    }
                }
            }

            (builder, terminator)
        });

        self.exits.pop().unwrap();

        (
            builder.finish(terminator.unwrap_or(BlockTerminator::jump(next))),
            (),
        )
    }

    /// Gets the type of the address of an lvalue.
    ///
    /// # Arguments
    /// - `lvalue`: the lvalue.
    ///
    /// # Returns
    /// The type of a pointer to it.
    ///
    /// # Examples
    /// ```ignore
    /// let address = builder.build_address_of(lvalue, self.address_type(lvalue));
    /// ```
    fn address_type(&self, lvalue: MirLValueId) -> Ty {
        self.ctx
            .type_arena
            .ptr(self.ctx.mir_context.lvalue(lvalue).ty)
    }

    fn compile_declaration(
        &mut self,
        builder: BlockBuilder<'ctx>,
        declaration: &mut DeclarationStatement,
    ) -> (BlockBuilder<'ctx>, ()) {
        let declaration_ty = self
            .ctx
            .type_arena
            .resolve_type(&declaration.declaration_type);
        let var = self
            .fn_builder
            .build_variable(declaration_ty);
        self.vars
            .insert(declaration.id.unwrap(), var);

        let Some(expr) = &mut declaration.expr else {
            return (builder, ());
        };

        let (mut builder, value) = self.compile_expr::<RValue>(builder, &mut expr.inner);
        builder.build_store(var, value);
        (builder, ())
    }

    fn compile_result(
        &mut self,
        builder: BlockBuilder<'ctx>,
        result: &mut ResultStatement,
    ) -> (BlockBuilder<'ctx>, BlockTerminator) {
        let (block_value, block_exit, exit_kind) =
            self.exits[self.exits.len() - (result.depth + 1)];

        let (mut builder, exit_value) = match exit_kind {
            ExitKind::LValue => {
                let (mut builder, lvalue) =
                    self.compile_expr::<LValue>(builder, &mut result.expr.inner);
                let addr_ty = self.address_type(lvalue);
                let addr = builder.build_address_of(lvalue, addr_ty);
                (builder, addr)
            }
            ExitKind::RValue => self.compile_expr::<RValue>(builder, &mut result.expr.inner),
        };

        builder.build_store(block_value, exit_value);
        (builder, BlockTerminator::jump(block_exit))
    }

    fn compile_expr<T: ValueCategory>(
        &mut self,
        mut builder: BlockBuilder<'ctx>,
        expr: &mut Expr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        match expr {
            Expr::Primary(primary_expr) => match &mut primary_expr.inner {
                PrimaryExpr::Var(var_expr) => {
                    let value = self.compile_var::<T>(&mut builder, var_expr);
                    (builder, value)
                }
                PrimaryExpr::Literal(literal_expr) => {
                    let value = self.compile_literal(&mut builder, literal_expr);
                    (builder, T::from_rvalue(value))
                }
                PrimaryExpr::Parens(expr) => self.compile_expr::<T>(builder, &mut expr.inner),
                PrimaryExpr::Block(block_expr) => {
                    self.compile_block::<T>(builder, &mut block_expr.inner)
                }
                PrimaryExpr::Call(call_expr) => {
                    let (builder, value) = self.compile_call(builder, &mut call_expr.inner);
                    (builder, T::from_rvalue(value))
                }
                PrimaryExpr::If(if_expr) => self.compile_if::<T>(builder, &mut if_expr.inner),
                PrimaryExpr::Loop(loop_epxr) => {
                    self.compile_loop::<T>(builder, &mut loop_epxr.inner)
                }
            },
            Expr::Assignment(assignment_expr) => {
                self.compile_assignment::<T>(builder, assignment_expr)
            }
            Expr::Index(index_expr) => self.compile_index::<T>(builder, &mut index_expr.inner),
            Expr::Cast(cast_expr) => {
                let (builder, value) = self.compile_cast(builder, &mut cast_expr.inner);
                (builder, T::from_rvalue(value))
            }
            Expr::Unary(unary_expr) => self.compile_unary::<T>(builder, &mut unary_expr.inner),
            Expr::Binary(binary_expr) => {
                let (builder, value) = self.compile_binary(builder, &mut binary_expr.inner);
                (builder, T::from_rvalue(value))
            }
        }
    }

    fn compile_binary(
        &mut self,
        builder: BlockBuilder<'ctx>,
        binary_expr: &mut BinaryExpr,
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

        let result_slot = self
            .fn_builder
            .build_variable(binary_expr.ty.unwrap());

        let (mut builder, left) = builder.with_inner(|builder| {
            self.compile_expr::<RValue>(builder, &mut binary_expr.left.inner)
        });

        let short_circuit_condition = match &binary_expr.operator.inner {
            BinaryOperator::And => builder.build_unary(left, mir::UnaryOperator::Not),
            BinaryOperator::Or => left,
            _ => builder.build_constant(
                Literal::Bool(false),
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

        let (mut builder, right) = builder.with_inner(|builder| {
            self.compile_expr::<RValue>(builder, &mut binary_expr.right.inner)
        });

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
            binary_expr.ty.unwrap(),
        );
        builder.build_store(result_slot, result);
        let mut builder =
            builder.finish(BlockTerminator::Jump(JumpInstruction { dest: merge_block }));

        let result_value = builder.build_load(result_slot);
        (builder, result_value)
    }

    fn compile_unary<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        unary_expr: &mut UnaryExpr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        match unary_expr.operator.inner {
            UnaryOperator::AddressOf => {
                let (mut builder, lvalue) =
                    self.compile_expr::<LValue>(builder, &mut unary_expr.expr.inner);
                let ptr_ty = self.address_type(lvalue);
                let addr_rvalue = builder.build_address_of(lvalue, ptr_ty);
                (builder, T::from_rvalue(addr_rvalue))
            }
            UnaryOperator::Deref => {
                let (mut builder, ptr) =
                    self.compile_expr::<RValue>(builder, &mut unary_expr.expr.inner);
                let deref_lvalue = builder.build_deref(ptr);
                let deref_value = T::from_lvalue(&mut builder, deref_lvalue);
                (builder, deref_value)
            }
            UnaryOperator::Not | UnaryOperator::BitwiseNot => {
                let (mut builder, operand) =
                    self.compile_expr::<RValue>(builder, &mut unary_expr.expr.inner);
                let result = builder.build_unary(operand, mir::UnaryOperator::Not);
                (builder, T::from_rvalue(result))
            }
            UnaryOperator::Negative => {
                let (mut builder, operand) =
                    self.compile_expr::<RValue>(builder, &mut unary_expr.expr.inner);
                let result = builder.build_unary(operand, mir::UnaryOperator::Neg);
                (builder, T::from_rvalue(result))
            }
        }
    }

    fn compile_cast(
        &mut self,
        builder: BlockBuilder<'ctx>,
        cast_expr: &mut CastExpr,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let (mut builder, operand) =
            self.compile_expr::<RValue>(builder, &mut cast_expr.expr.inner);
        let result = builder.build_cast(operand, cast_expr.ty.unwrap());
        (builder, result)
    }

    fn compile_index<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        index_expr: &mut IndexExpr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        let (builder, base) = self.compile_expr::<LValue>(builder, &mut index_expr.base.inner);
        let (mut builder, index) =
            self.compile_expr::<RValue>(builder, &mut index_expr.index.inner);

        let elem_ty = self
            .ctx
            .type_arena
            .element(self.ctx.mir_context.lvalue(base).ty)
            .expect("Checked by type checker");

        let index_lvalue = builder.build_index(base, index, elem_ty);
        let result = T::from_lvalue(&mut builder, index_lvalue);
        (builder, result)
    }

    fn compile_assignment<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        assignment_expr: &mut AssignmentExpr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        let (builder, assignee) =
            self.compile_expr::<LValue>(builder, &mut assignment_expr.assignee.inner);
        let (mut builder, value) =
            self.compile_expr::<RValue>(builder, &mut assignment_expr.expr.inner);

        builder.build_store(assignee, value);

        let result = T::from_lvalue(&mut builder, assignee);
        (builder, result)
    }

    fn compile_loop<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        loop_expr: &mut LoopExpr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        let block_slot_ty = T::block_slot_type(loop_expr.ty.unwrap(), self.ctx.type_arena);
        let exit_val = self
            .fn_builder
            .build_variable(block_slot_ty);

        // chained in reverse: the last one is built first
        let (builder, merge_block) = builder.chain();
        let (builder, else_block) = builder.chain();
        let (builder, loop_body_block) = builder.chain();
        let (builder, condition_block) = builder.chain();

        let builder = builder.finish(BlockTerminator::jump(condition_block));

        // condition
        let (builder, terminator) = if let Some(condition) = &mut loop_expr.condition {
            let (builder, condition_val) = builder
                .with_inner(|builder| self.compile_expr::<RValue>(builder, &mut condition.inner));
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
            let body = &mut loop_expr.body.inner;
            self.compile_block_2::<T>(builder, body, exit_val, Some(merge_block))
        });
        let mut builder = builder.finish(BlockTerminator::jump(condition_block));

        // else
        if let Some(otherwise) = &mut loop_expr.otherwise {
            (builder, ()) = builder.with_inner(|builder| {
                self.compile_block_2::<T>(builder, &mut otherwise.inner, exit_val, None)
            });
        }
        let mut builder = builder.finish(BlockTerminator::jump(merge_block));

        // merge
        let result_rvalue = builder.build_load(exit_val);
        let result = T::block_result(&mut builder, result_rvalue);
        (builder, result)
    }

    fn compile_if<T: ValueCategory>(
        &mut self,
        builder: BlockBuilder<'ctx>,
        if_expr: &mut IfExpr,
    ) -> (BlockBuilder<'ctx>, T::MirValue) {
        let result_ty = T::block_slot_type(if_expr.ty.unwrap(), self.ctx.type_arena);
        let result_slot = self
            .fn_builder
            .build_variable(result_ty);

        let (mut builder, merge_block) = builder.chain();

        for branch in &mut if_expr.branches {
            // chained in reverse: the last one is built first
            let (branch_builder, else_block) = builder.chain();
            let (branch_builder, then_block) = branch_builder.chain();

            let (branch_builder, condition_val) = branch_builder.with_inner(|builder| {
                self.compile_expr::<RValue>(builder, &mut branch.inner.condition)
            });
            let branch_builder = branch_builder.finish(BlockTerminator::branch(
                condition_val,
                then_block,
                else_block,
            ));

            // then
            let (branch_builder, ()) = branch_builder.with_inner(|builder| {
                let body = &mut branch.inner.body.inner;
                self.compile_block_2::<T>(builder, body, result_slot, None)
            });

            // the next branch is built in `else_block`
            builder = branch_builder.finish(BlockTerminator::jump(merge_block));
        }

        if let Some(otherwise) = &mut if_expr.otherwise {
            (builder, ()) = builder.with_inner(|builder| {
                self.compile_block_2::<T>(builder, &mut otherwise.inner, result_slot, None)
            });
        }
        let mut builder = builder.finish(BlockTerminator::jump(merge_block));

        // merge
        let value = builder.build_load(result_slot);
        let result = T::block_result(&mut builder, value);
        (builder, result)
    }

    fn compile_call(
        &mut self,
        mut builder: BlockBuilder<'ctx>,
        call_expr: &mut CallExpr,
    ) -> (BlockBuilder<'ctx>, MirRValueId) {
        let mut args = vec![];

        for arg_expr in &mut call_expr.args {
            let (arg_builder, arg) = self.compile_expr::<RValue>(builder, arg_expr);
            builder = arg_builder;
            args.push(arg);
        }

        let result =
            builder.build_call(call_expr.fn_name.inner.clone(), args, call_expr.ty.unwrap());
        (builder, result)
    }

    fn compile_literal(
        &mut self,
        builder: &mut BlockBuilder<'ctx>,
        literal_expr: &mut LiteralExpr,
    ) -> MirRValueId {
        builder.build_constant(literal_expr.value.inner.clone(), literal_expr.ty.unwrap())
    }

    fn compile_var<T: ValueCategory>(
        &mut self,
        builder: &mut BlockBuilder<'ctx>,
        var_expr: &mut VarExpr,
    ) -> T::MirValue {
        let lvalue = *self
            .vars
            .get(&var_expr.id.unwrap())
            .unwrap();

        T::from_lvalue(builder, lvalue)
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
