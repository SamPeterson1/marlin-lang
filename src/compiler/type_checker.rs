// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Checks types, and records them in the syntax tree.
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

use core::panic;
use std::any::Any;
use std::collections::HashMap;

use chumsky::span::SimpleSpan;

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
use crate::ast::ParsedType;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::Statement;
use crate::ast::UnaryExpr;
use crate::ast::UnaryOperator;
use crate::compiler::CompilerContext;
use crate::compiler::resolver::ResolvedType;
use crate::compiler::resolver::Ty;
use crate::compiler::vx_asm::Op;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Fills in `parsed_type` on every value-yielding expression, and panics on a type error.
/// Runs after the resolver, which has already given every var its declared type.
///
/// A block's type is the type of the `result`s that exit it (all must agree), or Void if none do.
pub struct TypeChecker<'ctx> {
    ctx: CompilerContext<'ctx>,
    /// The type each block `result` can exit yields so far, innermost last, and whether it has to be an lvalue.
    /// The type is None until a `result` exits it.
    block_stack: Vec<(Option<Ty>, bool)>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl<'ctx> TypeChecker<'ctx> {
    pub fn check(program: &mut Program, ctx: CompilerContext<'ctx>) {
        let mut checker = TypeChecker::<'ctx> { ctx, block_stack: vec![] };
        checker.check_program(program);
    }

    fn check_program(&mut self, program: &mut Program) {
        for item in &mut program.items {
            self.check_item(item);
        }
    }

    fn check_item(&mut self, item: &mut ProgramItem) {
        match item {
            ProgramItem::Fn(fn_item) => self.check_fn_item(fn_item),
        }
    }

    fn check_fn_item(&mut self, fn_item: &mut FnItem) {
        let ret_type = self
            .ctx
            .type_arena
            .resolve_type(&fn_item.ret_ty.inner);
        let block_type = self.check_block(&mut fn_item.body, false, false);

        if block_type != ret_type {
            panic!(
                "Function block type {:?} doesn't match its return type {:?}",
                block_type, ret_type
            );
        }
    }

    fn check_statement(&mut self, statement: &mut Statement) {
        match statement {
            Statement::Declaration(declaration) => self.check_declaration(&mut declaration.inner),
            Statement::Result(result) => {
                let depth = result.inner.depth;
                let index = self
                    .block_stack
                    .len()
                    .checked_sub(depth + 1)
                    .unwrap_or_else(|| panic!("result{} has no block to exit", "!".repeat(depth)));

                let (_, require_lvalue) = self.block_stack[index];

                let expr = &mut result.inner.expr;
                let ty = self.check_expr(expr, require_lvalue);

                match self.block_stack[index].0 {
                    None => {
                        self.block_stack[index].0 = Some(ty);
                    }
                    Some(earlier) => {
                        if earlier != ty {
                            panic!(
                                "this result yields {ty:?}, but an earlier result for the same block yields {earlier:?}",
                            )
                        }
                    }
                }
            }
            Statement::Expr(expr) => {
                self.check_expr(expr, false);
            }
            Statement::Empty => {}
        }
    }

    fn check_declaration(&mut self, declaration: &mut DeclarationStatement) {
        let declared = self
            .ctx
            .type_arena
            .resolve_type(&declaration.declaration_type.inner);

        if let Some(expr) = &mut declaration.expr {
            let ty = self.check_expr(expr, false);
            if declared != ty {
                panic!(
                    "Declaration type {:?} is not the same as initialization type {:?}",
                    declared, ty
                );
            }
        }
    }

    fn check_expr(&mut self, expr: &mut Expr, require_lvalue: bool) -> Ty {
        match expr {
            Expr::Assignment(assignment) => {
                self.check_assignment(&mut assignment.inner, require_lvalue)
            }
            Expr::Binary(binary) => {
                if require_lvalue {
                    panic!("Binary expression cannot be an lvalue");
                }
                self.check_binary(&mut binary.inner)
            }
            Expr::Cast(cast) => {
                if require_lvalue {
                    panic!("Cast expression cannot be an lvalue");
                }
                self.check_cast(cast)
            }
            Expr::Index(index) => self.check_index(&mut index.inner),
            Expr::Unary(unary) => self.check_unary(&mut unary.inner, require_lvalue),
            Expr::Primary(primary) => match &mut primary.inner {
                PrimaryExpr::Literal(literal) => {
                    if require_lvalue {
                        panic!("Literal expression cannot be an lvalue");
                    }
                    self.check_literal(&mut literal.inner, false)
                }
                PrimaryExpr::Var(var) => var.ty.expect("resolved"),
                PrimaryExpr::Parens(expr) => self.check_expr(&mut expr.inner, require_lvalue),
                PrimaryExpr::Call(call) => {
                    if require_lvalue {
                        panic!("Call expression cannot be an lvalue");
                    }
                    self.check_call(&mut call.inner)
                }
                PrimaryExpr::Loop(loop_expr) => {
                    self.check_loop(&mut loop_expr.inner, require_lvalue)
                }
                PrimaryExpr::If(if_expr) => self.check_if(&mut if_expr.inner, require_lvalue),
                PrimaryExpr::Block(block) => {
                    self.check_block(&mut block.inner, require_lvalue, false)
                }
            },
        }
    }

    fn check_cast(&mut self, cast: &mut CastExpr) -> Ty {
        let cast_ty = self
            .ctx
            .type_arena
            .resolve_type(&cast.cast_ty);
        let expr_ty = self.check_expr(&mut cast.expr.inner, false);

        let is_number = |ty: Ty| ty.is_integer() || ty.is_float();
        let is_address = match (&*expr_ty, &*cast_ty) {
            (_, ResolvedType::Ptr(_)) if expr_ty.is_integer() => true,
            (ResolvedType::Ptr(_), _) if cast_ty.is_integer() => true,
            _ => false,
        };
        if is_address || (is_number(expr_ty) && is_number(cast_ty)) {
            cast.ty = Some(cast_ty);
            return cast_ty;
        }

        let expr_base_ty = if let ResolvedType::Ptr(ty) = *expr_ty
            && let ResolvedType::Array(ty) = &*ty
        {
            ty.ty
        } else {
            panic!("Can only cast from pointer to array type");
        };

        let cast_base_ty = if let ResolvedType::Ptr(ty) = *cast_ty
            && let ResolvedType::Slice(ty) = *ty
        {
            ty
        } else {
            panic!("Can only cast to pointer to slice type");
        };

        if expr_base_ty != cast_base_ty {
            panic!("Array-to-slice cast base types do not match");
        }

        cast.ty = Some(cast_ty);
        cast_ty
    }

    fn check_index(&mut self, index: &mut IndexExpr) -> Ty {
        let base_ty = self.check_expr(&mut index.base.inner, true);

        let element_ty = self
            .ctx
            .type_arena
            .element(base_ty)
            .unwrap_or_else(|| panic!("Can only array or slice types"));

        let index_ty = self.check_expr(&mut index.index.inner, false);

        if !index_ty.is_integer() {
            panic!("Can only index with integer type");
        }

        index.ty = Some(element_ty);
        element_ty
    }

    fn check_assignment(&mut self, assignment: &mut AssignmentExpr, require_lvalue: bool) -> Ty {
        let assignee = self.check_expr(&mut assignment.assignee, true);

        let ty = self.check_expr(&mut assignment.expr, false);

        if ty != assignee {
            panic!(
                "Assignee type {:?} is not the same as assignment type {:?}",
                assignee, ty
            );
        }

        assignment.ty = Some(ty);
        ty
    }

    // mirrors compile_loop: the condition and body both run inside the loop block
    fn check_loop(&mut self, loop_expr: &mut LoopExpr, require_lvalue: bool) -> Ty {
        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        if let Some(condition) = &mut loop_expr.condition {
            let ty = self.check_expr(condition, false);

            if ty != bool_ty {
                panic!("Loop condition must be of type bool, got {:?}", ty);
            }
        }
        let ty = self.check_block(&mut loop_expr.body.inner, require_lvalue, true);

        let void_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Void);
        if ty != void_ty && loop_expr.condition.is_some() && loop_expr.otherwise.is_none() {
            panic!("non-void while without else has undefined result");
        }

        if let Some(else_block) = &mut loop_expr.otherwise {
            let else_ty = self.check_block(&mut else_block.inner, require_lvalue, false);
            if ty != else_ty {
                panic!(
                    "While loop block has type {:?} while else block has type {:?}",
                    ty, else_ty
                );
            }
        }

        loop_expr.body.inner.ty = Some(ty);
        loop_expr.ty = Some(ty);
        ty
    }

    fn check_if(&mut self, if_expr: &mut IfExpr, require_lvalue: bool) -> Ty {
        let mut ty: Option<Ty> = None;
        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        for branch in &mut if_expr.branches {
            let condition_ty = self.check_expr(&mut branch.condition, false);

            if condition_ty != bool_ty {
                panic!("If condition must be of type bool, got {:?}", condition_ty);
            }

            let block_ty = self.check_block(&mut branch.body.inner, require_lvalue, false);

            if let Some(ty) = &mut ty {
                if *ty != block_ty {
                    panic!("Mismatched type {:?} and {:?}", ty, block_ty);
                }
            } else {
                ty = Some(block_ty);
            }
        }

        if let Some(otherwise) = &mut if_expr.otherwise {
            let block_ty = self.check_block(&mut otherwise.inner, require_lvalue, false);

            if let Some(ty) = &mut ty {
                if *ty != block_ty {
                    panic!("Mismatched type {:?} and {:?}", ty, block_ty);
                }
            } else {
                ty = Some(block_ty);
            }
        }

        let void_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Void);
        if ty.unwrap() != void_ty && if_expr.otherwise.is_none() {
            panic!("non-void if without else has undefined result");
        }

        if_expr.ty = Some(ty.unwrap());
        ty.unwrap()
    }

    fn check_block(
        &mut self,
        block: &mut BlockExpr,
        require_lvalue: bool,
        allow_undefined_result: bool,
    ) -> Ty {
        self.block_stack
            .push((None, require_lvalue));

        let mut ends_in_result = true;
        for statement in &mut block.statements {
            ends_in_result = matches!(statement.inner, Statement::Result(_));
            self.check_statement(&mut statement.inner);
        }

        let void_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Void);

        let (result_ty, _) = self.block_stack.pop().unwrap();
        if require_lvalue && result_ty.is_none() {
            panic!("Expression without a value cannot be an lvalue");
        }
        let ty = result_ty.unwrap_or(void_ty);

        if !allow_undefined_result && !ends_in_result && ty != void_ty {
            panic!("Block has undefined result");
        }

        block.ty = Some(ty);

        ty
    }

    fn check_call(&mut self, call: &mut CallExpr) -> Ty {
        let n_fn_args = call
            .fn_ty
            .as_ref()
            .unwrap()
            .arg_types
            .len();

        let n_call_args = call.args.len();

        if n_call_args != n_fn_args {
            panic!(
                "Called function that takes {} arguments with {} arguments.",
                n_fn_args, n_call_args
            )
        }

        for (i, arg) in call.args.iter_mut().enumerate() {
            let arg_ty = call.fn_ty.as_ref().unwrap().arg_types[i];
            if self.check_expr(arg, false) != arg_ty {
                panic!("Call arg mismatch!");
            }
        }
        call.ty = Some(call.fn_ty.as_ref().unwrap().ret_ty);

        call.fn_ty.as_ref().unwrap().ret_ty
    }

    fn check_binary(&mut self, binary: &mut BinaryExpr) -> Ty {
        let operator = binary.operator.inner;

        let left = self.check_expr(&mut binary.left, false);
        let right = self.check_expr(&mut binary.right, false);

        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        use BinaryOperator::*;
        let (allowed, compares) = match operator {
            Plus | Minus | Times | Divide | Modulo => (left.is_integer() || left.is_float(), false),
            BitwiseAnd | BitwiseOr | BitwiseXor => (left.is_integer() || left == bool_ty, false),
            LeftShift | RightShift => (left.is_integer(), false),
            And | Or => (left == bool_ty, false),
            Less | LessEqual | Greater | GreaterEqual => {
                (left.is_integer() || left.is_float(), true)
            }
            Equal | NotEqual => (
                left.is_integer() || left.is_float() || left == bool_ty,
                true,
            ),
        };

        if !allowed {
            panic!("{operator:?} does not take {left:?}",);
        }
        if right != left {
            panic!(
                "both sides of {operator:?} must have the same type: left is {left:?}, right is {right:?}",
            );
        }

        let ty = if compares { bool_ty } else { left };
        binary.ty = Some(ty);
        ty
    }

    fn check_unary(&mut self, unary: &mut UnaryExpr, require_lvalue: bool) -> Ty {
        if require_lvalue && unary.operator.inner != UnaryOperator::Deref {
            panic!("non-deref unary expression cannot be an lvalue");
        }

        let operator = &unary.operator.inner;

        if *operator == UnaryOperator::AddressOf {
            let pointee_ty = self.check_expr(&mut unary.expr, true);
            let ptr_ty = self.ctx.type_arena.ptr(pointee_ty);
            unary.ty = Some(ptr_ty);
            return ptr_ty;
        }

        if *operator == UnaryOperator::Deref {
            let deref_ty = match *self.check_expr(&mut unary.expr, false) {
                ResolvedType::Ptr(ty) => ty,
                _ => {
                    panic!("deref but not a pointer");
                }
            };

            unary.ty = Some(deref_ty);
            return deref_ty;
        }

        let operand = if *operator == UnaryOperator::Negative
            && let Expr::Primary(primary) = &mut *unary.expr.inner
            && let PrimaryExpr::Literal(literal) = &mut primary.inner
        {
            self.check_literal(&mut literal.inner, true)
        } else {
            self.check_expr(&mut unary.expr, false)
        };

        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        let allowed = match operator {
            UnaryOperator::Negative => {
                operand.is_float() || (operand.is_integer() && !operand.is_unsigned())
            }
            // logical only: on an integer, MIR's Not would be bitwise
            UnaryOperator::Not => operand == bool_ty,
            UnaryOperator::BitwiseNot => operand.is_integer(),
            UnaryOperator::Deref | UnaryOperator::AddressOf => unreachable!(),
        };

        if !allowed {
            panic!("{operator:?} does not take {operand:?}",);
        }

        unary.ty = Some(operand);
        operand
    }

    /// `negated` is whether the literal is the operand of a `-`, which puts one more in range of a signed type,
    /// such as 2^63 of an i64.
    fn check_literal(&mut self, literal: &mut LiteralExpr, negated: bool) -> Ty {
        let ty = match &literal.value.inner {
            Literal::Int(value, suffix) => {
                let (ty, max) = match suffix {
                    IntSuffix::I8 => (BasicType::I8, i8::MAX as u64 + negated as u64),
                    IntSuffix::U8 => (BasicType::U8, u8::MAX as u64),
                    IntSuffix::I32 => (BasicType::I32, i32::MAX as u64 + negated as u64),
                    IntSuffix::U32 => (BasicType::U32, u32::MAX as u64),
                    IntSuffix::I64 => (BasicType::I64, i64::MAX as u64 + negated as u64),
                    IntSuffix::U64 => (BasicType::U64, u64::MAX),
                };
                if *value > max {
                    panic!("integer literal is out of range");
                }
                self.ctx.type_arena.basic(ty)
            }
            Literal::Float(_, FloatSuffix::F32) => self
                .ctx
                .type_arena
                .basic(BasicType::F32),
            Literal::Float(_, FloatSuffix::F64) => self
                .ctx
                .type_arena
                .basic(BasicType::F64),
            Literal::Bool(_) => self
                .ctx
                .type_arena
                .basic(BasicType::Boolean),
            Literal::String(s) => {
                let char_ty = self.ctx.type_arena.basic(BasicType::U8);
                let char_arr_ty = self
                    .ctx
                    .type_arena
                    .array(char_ty, s.len() as u64 + 1);
                self.ctx.type_arena.ptr(char_arr_ty)
            }
        };
        literal.ty = Some(ty);
        ty
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_type_checker.rs"]
mod test;
