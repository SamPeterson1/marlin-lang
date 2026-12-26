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

use std::collections::HashMap;

use ResolvedTypeEnum::Boolean;
use ResolvedTypeEnum::Char;
use ResolvedTypeEnum::Double;
use ResolvedTypeEnum::Integer;
use chumsky::span::SimpleSpan;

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
use crate::ast::ParsedType;
use crate::ast::ParsedTypeEnum;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::Statement;
use crate::ast::UnaryExpr;
use crate::ast::UnaryOperator;
use crate::compiler::resolver::ResolvedType;
use crate::compiler::resolver::ResolvedTypeEnum;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Fills in `parsed_type` on every value-yielding expression, and panics on a type error.
/// Runs after the resolver, which has already given every var its declared type.
///
/// A block's type is the type of the `result`s that exit it (all must agree), or Void if none do.
pub struct TypeChecker {
    /// The type each block `result` can exit yields so far, innermost last. None until a `result` exits it.
    /// Pushed and popped exactly where the compiler pushes its `block_stack`, so `result!...` depths line up.
    block_stack: Vec<Option<ResolvedType>>,
    block_exits: u32,
}

/*

{

    if <condition> {
        result!
    } - this block ends with value 1 else {
        if <condition> {
            result!!
        } - this block ends with value 2 else {
            result!!
        } - this block ends with value 2
    } - this block ends with value 1

}


*/

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl TypeChecker {
    pub fn check(program: &mut Program) {
        // the bottom entry is the function body; nothing reads its type yet
        let mut checker = Self { block_stack: vec![None], block_exits: 0 };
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
        let ret_type = fn_item.ret_ty.inner.into();
        let block_type = self.check_block(&mut fn_item.body);

        if block_type != ret_type {
            panic!("AhhH!! {:?} {:?}", block_type, ret_type);
        }
    }

    fn check_statement(&mut self, statement: &mut Statement) {
        match statement {
            Statement::Declaration(declaration) => self.check_declaration(&mut declaration.inner),
            Statement::Result(result) => {
                let depth = result.inner.depth;

                if self.block_exits == 0 {
                    self.block_exits = depth as u32 + 1;
                }

                let expr = &mut result.inner.expr;
                let ty = self.check_expr(expr);

                let index = self
                    .block_stack
                    .len()
                    .checked_sub(depth + 1)
                    .unwrap_or_else(|| panic!("result{} has no block to exit", "!".repeat(depth)));

                match self.block_stack[index] {
                    None => self.block_stack[index] = Some(ty),
                    Some(earlier) if earlier != ty => {
                        panic!(
                            "this result yields {ty:?}, but an earlier result for the same block yields {earlier:?}",
                        )
                    }
                    Some(_) => {}
                }
            }
            Statement::Expr(expr) => {
                self.check_expr(expr);
            }
            Statement::Empty => {}
        }
    }

    fn check_declaration(&mut self, declaration: &mut DeclarationStatement) {
        let declared: ResolvedType = declaration
            .declaration_type
            .inner
            .into();

        if let Some(expr) = &mut declaration.expr {
            let ty = self.check_expr(expr);

            if declared != ty {
                panic!(
                    "Declaration type {:?} is not the same as initialization type {:?}",
                    declared, ty
                );
            }
        }
    }

    fn check_expr(&mut self, expr: &mut Expr) -> ResolvedType {
        match expr {
            Expr::Assignment(assignment) => self.check_assignment(&mut assignment.inner),
            Expr::Binary(binary) => self.check_binary(&mut binary.inner),
            Expr::Unary(unary) => self.check_unary(&mut unary.inner),
            Expr::Primary(primary) => match &mut primary.inner {
                PrimaryExpr::Literal(literal) => Self::check_literal(&mut literal.inner, false),
                PrimaryExpr::Var(var) => var.ty.expect("resolved"),
                PrimaryExpr::Parens(expr) => self.check_expr(&mut expr.inner),
                PrimaryExpr::Call(call) => self.check_call(&mut call.inner),
                PrimaryExpr::Alloc(alloc) => self.check_alloc(&mut alloc.inner),
                PrimaryExpr::Loop(loop_expr) => self.check_loop(&mut loop_expr.inner),
                PrimaryExpr::If(if_expr) => self.check_if(&mut if_expr.inner),
                PrimaryExpr::Block(block) => self.check_block(&mut block.inner),
            },
        }
    }

    fn check_assignment(&mut self, assignment: &mut AssignmentExpr) -> ResolvedType {
        let assignee = self.check_expr(&mut assignment.assignee);

        if !assignee.is_lvalue {
            panic!("Assignment to non-lvalue");
        }

        let ty = self.check_expr(&mut assignment.expr);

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
    fn check_loop(&mut self, loop_expr: &mut LoopExpr) -> ResolvedType {
        if let Some(condition) = &mut loop_expr.condition {
            let ty = self.check_expr(condition);

            if ty != ResolvedTypeEnum::Boolean.into() {
                panic!("Loop condition must be of type bool, got {:?}", ty);
            }
        }
        let ty = self.check_block(&mut loop_expr.body.inner);

        loop_expr.body.inner.ty = Some(ty);
        loop_expr.ty = Some(ty);
        ty
    }

    // mirrors compile_if: conditions are not exit targets, and every arm stores into the one Choice result,
    // so all arms share a single block_stack entry
    fn check_if(&mut self, if_expr: &mut IfExpr) -> ResolvedType {
        let prev_block_exits = self.block_exits;
        let mut cond_fnz_exits = 0;
        let mut min_exits: Option<u32> = None;

        let mut ty = None;

        for branch in &mut if_expr.branches {
            println!("if condition {:?}", branch.condition.span);
            self.block_exits = 0;
            let condition_ty = self.check_expr(&mut branch.condition);
            let condition_exits = self.block_exits;
            println!(
                "if condition {:?} exits {:?}",
                branch.condition.span, condition_exits
            );

            if condition_ty != ResolvedTypeEnum::Boolean.into() {
                panic!("If condition must be of type bool, got {:?}", condition_ty);
            }

            self.block_exits = 0;
            let block_ty = self.check_block(&mut branch.body.inner);
            let body_exits = self.block_exits;

            if cond_fnz_exits == 0 {
                cond_fnz_exits = condition_exits;
            }

            let branch_fnz_exits = if cond_fnz_exits == 0 {
                body_exits
            } else {
                cond_fnz_exits
            };

            min_exits = Some(match min_exits {
                Some(min_exits) => min_exits.min(branch_fnz_exits),
                None => branch_fnz_exits,
            });

            if let Some(ty) = ty {
                if ty != block_ty {
                    panic!("Mismatched type {:?} and {:?}", ty, block_ty);
                }
            } else {
                ty = Some(block_ty);
            }
        }

        if let Some(otherwise) = &mut if_expr.otherwise {
            self.block_exits = 0;
            let block_ty = self.check_block(&mut otherwise.inner);
            let body_exits = self.block_exits;

            println!("Else block {:?} exits {:?}", otherwise.span, body_exits);

            let branch_fnz_exits = if cond_fnz_exits == 0 {
                body_exits
            } else {
                cond_fnz_exits
            };

            min_exits = Some(match min_exits {
                Some(min_exits) => min_exits.min(branch_fnz_exits),
                None => branch_fnz_exits,
            });

            if let Some(ty) = ty {
                if ty != block_ty {
                    panic!("Mismatched type {:?} and {:?}", ty, block_ty);
                }
            } else {
                ty = Some(block_ty);
            }
        }

        println!("If min exits {:?}", min_exits);

        if prev_block_exits == 0 {
            self.block_exits = min_exits.unwrap();
        } else {
            self.block_exits = prev_block_exits;
        }

        if_expr.ty = Some(ty.unwrap());
        ty.unwrap()
    }

    fn check_block(&mut self, block: &mut BlockExpr) -> ResolvedType {
        let backup_block_exits = self.block_exits;
        self.block_exits = 0;
        self.block_stack.push(None);

        for statement in &mut block.statements {
            self.check_statement(&mut statement.inner);
        }

        let ty = self
            .block_stack
            .pop()
            .unwrap()
            .unwrap_or_else(|| ResolvedTypeEnum::Void.into());
        block.ty = Some(ty);

        if self.block_exits == 0 && ty != ResolvedTypeEnum::Void.into() {
            panic!("Block is not guaranteed to exit with type {:?}", ty);
        } else if self.block_exits > 0 {
            self.block_exits -= 1;
        }

        if backup_block_exits != 0 {
            self.block_exits = backup_block_exits;
        }

        ty
    }

    fn check_alloc(&mut self, alloc: &mut AllocExpr) -> ResolvedType {
        let mut alloc_ty: ResolvedType = alloc.alloc_ty.inner.into();
        alloc_ty.ptr_levels += 1;
        alloc.ty = Some(alloc_ty);
        alloc_ty
    }

    fn check_call(&mut self, call: &mut CallExpr) -> ResolvedType {
        for (i, arg) in call.args.iter_mut().enumerate() {
            if self.check_expr(arg) != call.fn_ty.as_ref().unwrap().arg_types[i] {
                panic!("Call arg mismatch!");
            }
        }
        call.ty = Some(call.fn_ty.as_ref().unwrap().ret_ty);

        call.fn_ty.as_ref().unwrap().ret_ty
    }

    fn check_binary(&mut self, binary: &mut BinaryExpr) -> ResolvedType {
        let left = self.check_expr(&mut binary.left);
        let right = self.check_expr(&mut binary.right);
        let operator = binary.operator.inner;

        let int_ty = ResolvedTypeEnum::Integer.into();
        let char_ty = ResolvedTypeEnum::Char.into();
        let double_ty = ResolvedTypeEnum::Double.into();
        let bool_ty = ResolvedTypeEnum::Boolean.into();

        // a[i]: `a` must be a pointer and `i` an int; the result is the element, which can be assigned to
        if operator == BinaryOperator::Index {
            if left.ptr_levels == 0 {
                panic!("only a pointer can be indexed, found {left:?}",);
            }
            if right != int_ty {
                panic!("an index must be an int, found {right:?}",);
            }

            let mut ty = left;
            ty.ptr_levels -= 1;
            ty.is_lvalue = true;
            binary.ty = Some(ty);
            return ty;
        }

        // which operand types the operator takes (both sides must match), and whether it yields Boolean
        use BinaryOperator::*;
        let (allowed, compares): (&[ResolvedType], bool) = match operator {
            Plus | Minus | Times | Divide | Modulo => (&[int_ty, char_ty, double_ty], false),
            BitwiseAnd | BitwiseOr | BitwiseXor => (&[int_ty, char_ty, bool_ty], false),
            LeftShift | RightShift => (&[int_ty, char_ty], false),
            And | Or => (&[bool_ty], false),
            Less | LessEqual | Greater | GreaterEqual => (&[int_ty, char_ty, double_ty], true),
            Equal | NotEqual => (&[int_ty, char_ty, double_ty, bool_ty], true),
            Index => unreachable!("checked above"),
        };

        if operator == BinaryOperator::Plus && left.ptr_levels > 0 {
            if !allowed.contains(&right) {
                panic!("{operator:?} does not take right {right:?}",);
            }
        } else {
            if !allowed.contains(&left) {
                panic!("{operator:?} does not take {left:?}",);
            }
            if right != left {
                panic!(
                    "both sides of {operator:?} must have the same type: left is {left:?}, right is {right:?}",
                );
            }
        }

        let ty = if compares {
            ResolvedTypeEnum::Boolean.into()
        } else {
            left.as_rvalue()
        };
        binary.ty = Some(ty);
        ty
    }

    fn check_unary(&mut self, unary: &mut UnaryExpr) -> ResolvedType {
        let operator = &unary.operator.inner;
        let operand = if *operator == UnaryOperator::Negative
            && let Expr::Primary(primary) = &mut *unary.expr.inner
            && let PrimaryExpr::Literal(literal) = &mut primary.inner
        {
            Self::check_literal(&mut literal.inner, true)
        } else {
            self.check_expr(&mut unary.expr)
        };

        let int_ty = ResolvedTypeEnum::Integer.into();
        let char_ty = ResolvedTypeEnum::Char.into();
        let double_ty = ResolvedTypeEnum::Double.into();
        let bool_ty = ResolvedTypeEnum::Boolean.into();

        if *operator == UnaryOperator::Deref {
            let mut deref_ty = operand;
            if deref_ty.ptr_levels > 0 {
                println!("Deref! {:?}", deref_ty);
                deref_ty.ptr_levels -= 1;
                deref_ty.is_lvalue = true;
                println!("Deref after! {:?}", deref_ty);
            } else {
                panic!("deref but not a pointer");
            }

            unary.ty = Some(deref_ty);
            deref_ty
        } else if *operator == UnaryOperator::AddressOf {
            if !operand.is_lvalue {
                panic!("can't take the address of a non-lvalue",);
            }

            let mut ptr_ty = operand.as_rvalue();
            ptr_ty.ptr_levels += 1;
            unary.ty = Some(ptr_ty);
            ptr_ty
        } else {
            let allowed: &[ResolvedType] = match operator {
                UnaryOperator::Negative => &[int_ty, char_ty, double_ty],
                // logical only: on an integer, MIR's Not would be bitwise
                UnaryOperator::Not => &[bool_ty],
                UnaryOperator::BitwiseNot => &[int_ty, char_ty],
                UnaryOperator::Deref | UnaryOperator::AddressOf => unreachable!(),
            };

            if !allowed.contains(&operand) {
                panic!("{operator:?} does not take {operand:?}",);
            }

            let ty = operand.as_rvalue();
            unary.ty = Some(ty);
            ty
        }
    }

    /// `negated` is whether the literal is the operand of a `-`, which puts 2^63 in range.
    fn check_literal(literal: &mut LiteralExpr, negated: bool) -> ResolvedType {
        let max_int = i64::MAX as u64 + negated as u64;
        let ty = match literal.value.inner {
            Literal::Int(value) if value > max_int => {
                panic!("integer literal is out of range",)
            }
            Literal::Int(_) => Integer.into(),
            Literal::Double(_) => Double.into(),
            Literal::Bool(_) => Boolean.into(),
            Literal::Char(_) => Char.into(),
            Literal::String(_) => ResolvedType { base_ty: Char, ptr_levels: 1, is_lvalue: false },
        };
        literal.ty = Some(ty);
        ty
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
