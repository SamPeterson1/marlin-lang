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

use crate::ast::AllocExpr;
use crate::ast::AssignmentExpr;
use crate::ast::BinaryExpr;
use crate::ast::BinaryOperator;
use crate::ast::BlockExpr;
use crate::ast::CallExpr;
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::FnItem;
use crate::ast::IfExpr;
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
use crate::compiler::mir;
use crate::compiler::mir::CallInstruction;
use crate::compiler::mir::Instruction;
use crate::compiler::mir::LiteralValue;
use crate::compiler::mir::MirBlockId;
use crate::compiler::mir::MirContext;
use crate::compiler::mir::MirFunction;
use crate::compiler::mir::MirType;
use crate::compiler::mir::MirValueId;
use crate::compiler::type_checker::ResolvedType;
use crate::compiler::type_checker::ResolvedTypeEnum;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub struct Compiler {
    mir_context: MirContext,
    vars: HashMap<VarId, MirValueId>,
    current_function: Option<String>,
    /// The blocks `result` can exit, innermost last.
    block_stack: Vec<MirBlockId>,
    lvalue_mode: Vec<bool>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Compiler {
    pub fn new() -> Self {
        let mut context = MirContext::new();
        let body = context.alloc_block();
        Self {
            mir_context: context,
            vars: HashMap::new(),
            current_function: None,
            block_stack: vec![body],
            lvalue_mode: vec![false],
        }
    }

    pub fn compile(mut self, program: &mut Program) -> MirContext {
        self.compile_program(program);
        self.mir_context
    }
}

impl<'ast> Compiler {
    fn resolved_type_to_mir_type(resolved_type: ResolvedType) -> MirType {
        if resolved_type.ptr_levels > 0 {
            MirType::Ptr
        } else {
            match resolved_type.base_ty {
                ResolvedTypeEnum::Integer => MirType::I64,
                ResolvedTypeEnum::Double => MirType::F64,
                ResolvedTypeEnum::Boolean => MirType::I1,
                ResolvedTypeEnum::Char => MirType::I8,
                ResolvedTypeEnum::Void => MirType::Void,
            }
        }
    }

    fn compile_program(&mut self, program: &mut Program) {
        for item in &mut program.items {
            self.compile_item(item);
        }
    }

    fn compile_item(&mut self, item: &mut ProgramItem) {
        match item {
            ProgramItem::Fn(fn_item) => self.compile_fn_item(fn_item),
        }
    }

    fn compile_fn_item(&mut self, fn_item: &mut FnItem) {
        let mut mir_fn = MirFunction {
            allocs: Vec::new(),
            args: Vec::new(),
            body: self.mir_context.alloc_block(),
            ty: Self::resolved_type_to_mir_type(fn_item.ret_ty.inner.into()),
            ret_val: None,
        };

        let body = mir_fn.body;

        for (_, var_id, ty) in &mut fn_item.args {
            let arg_value = self
                .mir_context
                .alloc_value(Self::resolved_type_to_mir_type(ty.inner.into()));
            mir_fn.args.push(arg_value);
            self.vars
                .insert(var_id.unwrap(), arg_value);
        }

        self.mir_context
            .fns
            .insert(fn_item.name.inner.clone(), mir_fn);
        self.current_function = Some(fn_item.name.inner.clone());

        let ret_val = self.compile_block(&fn_item.body, body);
        self.mir_context
            .fns
            .get_mut(&fn_item.name.inner)
            .unwrap()
            .ret_val = Some(ret_val);
    }

    fn compile_var(&mut self, node: &'ast VarExpr, block: MirBlockId) -> MirValueId {
        let id = node.id.expect("resolved");
        println!("Compile var: {:?}", node);
        let ptr = *self
            .vars
            .get(&id)
            .expect("Variable not found");

        if *self.lvalue_mode.last().unwrap() {
            ptr
        } else {
            let result_ty = Self::resolved_type_to_mir_type(node.ty.expect("resolved"));
            self.mir_context
                .build_load(block, ptr, result_ty)
        }
    }

    fn compile_declaration(&mut self, node: &'ast DeclarationStatement, block: MirBlockId) {
        let id = node.id.expect("resolved");
        let var_ty = Self::resolved_type_to_mir_type(node.declaration_type.inner.into());
        let ptr = self
            .mir_context
            .build_alloc(self.current_function.clone().unwrap(), var_ty);

        if let Some(expr) = &node.expr {
            let value = self.compile_expr(expr, block);
            self.mir_context
                .build_store(block, ptr, value);
        }

        self.vars.insert(id, ptr);
    }

    fn compile_statement(&mut self, node: &'ast Statement, block: MirBlockId) {
        match node {
            Statement::Declaration(declaration) => {
                self.compile_declaration(&declaration.inner, block);
            }
            Statement::Result(result) => {
                self.compile_result(&result.inner, block);
            }
            Statement::Expr(expr) => {
                self.compile_expr(expr, block);
            }
            Statement::Empty => {}
        };
    }

    fn compile_assignment(&mut self, node: &'ast AssignmentExpr, block: MirBlockId) -> MirValueId {
        self.lvalue_mode.push(true);
        let ptr = self.compile_expr(&node.assignee, block);
        self.lvalue_mode.pop();

        let value = self.compile_expr(&node.expr, block);
        self.mir_context
            .build_store(block, ptr, value);
        value
    }

    fn compile_result(&mut self, node: &'ast ResultStatement, block: MirBlockId) {
        let value = self.compile_expr(&node.expr, block);
        let dest = self
            .block_stack
            .len()
            .checked_sub(node.depth + 1)
            .map(|index| self.block_stack[index])
            .unwrap_or_else(|| panic!("result{} has no block to exit", "!".repeat(node.depth)));
        self.mir_context
            .build_exit(block, dest, value);
    }

    fn compile_expr(&mut self, node: &'ast Expr, block: MirBlockId) -> MirValueId {
        match node {
            Expr::Assignment(assignment) => self.compile_assignment(&assignment.inner, block),
            Expr::Binary(binary) => self.compile_binary(&binary.inner, block),
            Expr::Unary(unary) => self.compile_unary(&unary.inner, block),
            Expr::Primary(primary) => self.compile_primary(primary, block),
        }
    }

    fn compile_binary(&mut self, node: &'ast BinaryExpr, block: MirBlockId) -> MirValueId {
        let operator = match node.operator.inner {
            BinaryOperator::And => mir::BinaryOperator::BitAnd,
            BinaryOperator::Or => mir::BinaryOperator::BitOr,
            BinaryOperator::Plus => mir::BinaryOperator::Add,
            BinaryOperator::Minus => mir::BinaryOperator::Sub,
            BinaryOperator::Times => mir::BinaryOperator::Mul,
            BinaryOperator::Divide => mir::BinaryOperator::Div,
            BinaryOperator::Modulo => mir::BinaryOperator::Rem,
            BinaryOperator::BitwiseAnd => mir::BinaryOperator::BitAnd,
            BinaryOperator::BitwiseOr => mir::BinaryOperator::BitOr,
            BinaryOperator::BitwiseXor => mir::BinaryOperator::BitXor,
            BinaryOperator::LeftShift => mir::BinaryOperator::Shl,
            BinaryOperator::RightShift => mir::BinaryOperator::Shr,
            BinaryOperator::Equal => mir::BinaryOperator::Eq,
            BinaryOperator::NotEqual => mir::BinaryOperator::Ne,
            BinaryOperator::Less => mir::BinaryOperator::Lt,
            BinaryOperator::LessEqual => mir::BinaryOperator::Le,
            BinaryOperator::Greater => mir::BinaryOperator::Gt,
            BinaryOperator::GreaterEqual => mir::BinaryOperator::Ge,
            BinaryOperator::Index => return self.compile_index(node, block),
        };

        let left = self.compile_expr(&node.left, block);
        let false_value = self
            .mir_context
            .build_constant(block, LiteralValue::I1(false));
        let short_circuit = match node.operator.inner {
            BinaryOperator::And => {
                self.mir_context
                    .build_binary(block, left, false_value, mir::BinaryOperator::Eq)
            }
            BinaryOperator::Or => {
                self.mir_context
                    .build_binary(block, left, false_value, mir::BinaryOperator::Ne)
            }
            _ => false_value,
        };

        let result_ty = match operator {
            mir::BinaryOperator::Eq
            | mir::BinaryOperator::Ne
            | mir::BinaryOperator::Ge
            | mir::BinaryOperator::Gt
            | mir::BinaryOperator::Le
            | mir::BinaryOperator::Lt => MirType::I1,
            _ => self.mir_context.value(left).ty,
        };

        let (true_block, false_block, result) =
            self.mir_context
                .build_choice(block, short_circuit, result_ty);

        let mut right = self.compile_expr(&node.right, false_block);

        fn expr_ty(expr: &Expr) -> ResolvedType {
            match expr {
                Expr::Assignment(assignment_expr) => assignment_expr.ty.unwrap(),
                Expr::Binary(binary_expr) => binary_expr.inner.ty.unwrap(),
                Expr::Unary(unary_expr) => unary_expr.inner.ty.unwrap(),
                Expr::Primary(primary_expr) => match &primary_expr.inner {
                    PrimaryExpr::Call(call_expr) => call_expr.ty.unwrap(),
                    PrimaryExpr::Literal(literal_expr) => literal_expr.ty.unwrap(),
                    PrimaryExpr::Var(var_expr) => var_expr.ty.unwrap(),
                    PrimaryExpr::Parens(expr) => expr_ty(expr),
                    PrimaryExpr::Alloc(alloc_expr) => alloc_expr.ty.unwrap(),
                    PrimaryExpr::Loop(loop_expr) => loop_expr.ty.unwrap(),
                    PrimaryExpr::If(if_expr) => if_expr.ty.unwrap(),
                    PrimaryExpr::Block(block_expr) => block_expr.ty.unwrap(),
                },
            }
        }

        let left_ty = expr_ty(&node.left);

        if left_ty.ptr_levels > 0 {
            let elem_sz_bytes =
                Self::size_of(ResolvedType { ptr_levels: left_ty.ptr_levels - 1, ..left_ty });

            let elem_sz_value = self
                .mir_context
                .build_constant(false_block, LiteralValue::I64(elem_sz_bytes));
            println!("Elem_sz_value {:?} old right {:?}", elem_sz_value, right);
            right = self.mir_context.build_binary(
                false_block,
                right,
                elem_sz_value,
                mir::BinaryOperator::Mul,
            );
            println!("New right {:?}", right);
        }

        let binary_value = self
            .mir_context
            .build_binary(false_block, left, right, operator);
        self.mir_context
            .build_exit(false_block, false_block, binary_value);
        self.mir_context
            .build_exit(true_block, true_block, left);

        result
    }

    // a[i] computes the address a + i * size and, unless an lvalue is wanted, loads from it
    fn compile_index(&mut self, node: &'ast BinaryExpr, block: MirBlockId) -> MirValueId {
        let elem_ty = node.ty.expect("type checked");

        self.lvalue_mode.push(false);
        let base = self.compile_expr(&node.left, block);
        let index = self.compile_expr(&node.right, block);
        self.lvalue_mode.pop();

        let size = self
            .mir_context
            .build_constant(block, LiteralValue::I64(Self::size_of(elem_ty)));
        let offset = self
            .mir_context
            .build_binary(block, index, size, mir::BinaryOperator::Mul);
        let ptr = self
            .mir_context
            .build_binary(block, base, offset, mir::BinaryOperator::Add);

        if *self.lvalue_mode.last().unwrap() {
            ptr
        } else {
            self.mir_context
                .build_load(block, ptr, Self::resolved_type_to_mir_type(elem_ty))
        }
    }

    /// The size in bytes of a value of type `ty` in memory.
    fn size_of(ty: ResolvedType) -> i64 {
        if ty.ptr_levels > 0 {
            return 8;
        }
        match ty.base_ty {
            ResolvedTypeEnum::Boolean => 1,
            ResolvedTypeEnum::Char => 1,
            ResolvedTypeEnum::Double => 8,
            ResolvedTypeEnum::Integer => 8,
            ResolvedTypeEnum::Void => 1,
        }
    }

    fn compile_unary(&mut self, node: &'ast UnaryExpr, block: MirBlockId) -> MirValueId {
        match *node.operator {
            UnaryOperator::BitwiseNot | UnaryOperator::Not => {
                let operand = self.compile_expr(&node.expr, block);
                self.mir_context
                    .build_unary(block, operand, mir::UnaryOperator::Not)
            }
            UnaryOperator::Negative => {
                let operand = self.compile_expr(&node.expr, block);
                self.mir_context
                    .build_unary(block, operand, mir::UnaryOperator::Neg)
            }
            UnaryOperator::AddressOf => {
                self.lvalue_mode.push(true);
                let ptr = self.compile_expr(&node.expr, block);
                self.lvalue_mode.pop();
                ptr
            }
            UnaryOperator::Deref => {
                self.lvalue_mode.push(false);
                let operand = self.compile_expr(&node.expr, block);
                self.lvalue_mode.pop();

                if *self.lvalue_mode.last().unwrap() {
                    operand
                } else {
                    self.mir_context.build_load(
                        block,
                        operand,
                        Self::resolved_type_to_mir_type(node.ty.unwrap()),
                    )
                }
            }
        }
    }

    fn compile_primary(&mut self, node: &'ast PrimaryExpr, block: MirBlockId) -> MirValueId {
        match node {
            PrimaryExpr::Call(call) => self.compile_call(&*call, block),
            PrimaryExpr::Literal(literal) => self.compile_literal(literal, block),
            PrimaryExpr::Var(var) => self.compile_var(var, block),
            PrimaryExpr::Parens(expr) => self.compile_expr(&*expr, block),
            PrimaryExpr::Alloc(alloc) => self.compile_alloc(&*alloc),
            PrimaryExpr::Loop(loop_expr) => self.compile_loop(&loop_expr.inner, block),
            PrimaryExpr::If(if_expr) => self.compile_if(&if_expr.inner, block),
            PrimaryExpr::Block(block_expr) => self.compile_block(&block_expr.inner, block),
        }
    }

    fn compile_alloc(&mut self, node: &'ast AllocExpr) -> MirValueId {
        let mut alloc_ty = node.ty.unwrap();
        alloc_ty.ptr_levels -= 1;
        self.mir_context.build_array_alloc(
            self.current_function.clone().unwrap(),
            Self::resolved_type_to_mir_type(alloc_ty),
            node.size.inner as u32,
        )
    }

    fn compile_call(&mut self, node: &'ast CallExpr, block: MirBlockId) -> MirValueId {
        let mut args = Vec::new();

        for arg in &node.args {
            args.push(self.compile_expr(arg, block));
        }

        let dest = self
            .mir_context
            .alloc_value(Self::resolved_type_to_mir_type(node.ty.unwrap()));
        self.mir_context
            .block_mut(block)
            .instructions
            .push(Instruction::Call(CallInstruction {
                fn_name: node.fn_name.inner.clone(),
                arguments: args,
                dest,
            }));

        dest
    }

    fn compile_literal(&mut self, node: &'ast LiteralExpr, block: MirBlockId) -> MirValueId {
        let value = match *node.value {
            Literal::Int(value) => LiteralValue::I64(value as i64), //TODO: stupid
            Literal::Double(value) => LiteralValue::F64(value.into_inner()),
            Literal::Bool(value) => LiteralValue::I1(value),
            Literal::Char(value) => LiteralValue::I8(value),
            Literal::String(ref value) => LiteralValue::String(value.clone()),
        };

        self.mir_context
            .build_constant(block, value)
    }

    fn compile_loop(&mut self, node: &'ast LoopExpr, block: MirBlockId) -> MirValueId {
        let (loop_block, loop_value) = self.mir_context.build_block(
            block,
            Self::resolved_type_to_mir_type(node.ty.expect("type checked")),
        );
        self.block_stack.push(loop_block);

        if let Some(condition) = &node.condition {
            let result = self.compile_expr(&condition, loop_block);
            let done = self
                .mir_context
                .build_unary(loop_block, result, mir::UnaryOperator::Not);
            // leaving because the condition failed gives the loop no value
            self.mir_context
                .build_conditional_exit(loop_block, loop_block, done, None);
        }

        // the body is the loop block itself, so `result` in it exits the loop
        self.compile_statements(&node.body, loop_block);

        self.mir_context
            .build_jump(loop_block, loop_block);
        self.block_stack.pop();

        loop_value
    }

    /// The whole if / else-if / else chain is one Choice, so every body is one level deep for `result`.
    /// Its arms compile into their own blocks, and the Choice goes into `block` after them.
    fn compile_if(&mut self, node: &'ast IfExpr, block: MirBlockId) -> MirValueId {
        let mut arms = vec![];
        for branch in &node.branches {
            // conditions are not exit targets, so their block is not pushed
            let condition_block = self.mir_context.alloc_block();
            let condition = self.compile_expr(&branch.condition, condition_block);

            let body = self.mir_context.alloc_block();
            self.compile_body(&branch.body, body);
            arms.push(mir::ChoiceArm { condition_block, condition, body });
        }

        let otherwise = node
            .otherwise
            .as_ref()
            .map(|otherwise| {
                let body = self.mir_context.alloc_block();
                self.compile_body(otherwise, body);
                body
            });

        self.mir_context.build_choice_chain(
            block,
            arms,
            otherwise,
            Self::resolved_type_to_mir_type(node.ty.expect("type checked")),
        )
    }

    fn compile_block(&mut self, node: &'ast BlockExpr, block: MirBlockId) -> MirValueId {
        let (inner_block, block_result) = self.mir_context.build_block(
            block,
            Self::resolved_type_to_mir_type(node.ty.expect("type checked")),
        );
        self.compile_body(node, inner_block);
        block_result
    }

    /// Compiles `body` into `into` as a block that `result` exits.
    fn compile_body(&mut self, body: &'ast BlockExpr, into: MirBlockId) {
        self.block_stack.push(into);
        self.compile_statements(body, into);
        self.block_stack.pop();
    }

    fn compile_statements(&mut self, body: &'ast BlockExpr, into: MirBlockId) {
        for statement in &body.statements {
            self.compile_statement(&statement.inner, into);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
