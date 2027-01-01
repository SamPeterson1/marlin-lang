// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// TODO: briefly describe this file.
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

use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;

use crate::ast::Expr;
use crate::ast::PrimaryExpr;
use crate::compiler::types::Ty;
use crate::hir::AssignmentExpr;
use crate::hir::FieldExpr;
use crate::hir::HirResolver;
use crate::hir::IndexExpr;
use crate::hir::RValue;
use crate::hir::Scope;
use crate::hir::VarExpr;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub struct LValue {
    pub kind: LValueKind,
    pub ty: Ty,
}

#[derive(Clone)]
pub enum LValueKind {
    Var(SimpleSpanned<VarExpr, Position>),
    Deref(Box<SimpleSpanned<RValue, Position>>),
    Index(SimpleSpanned<IndexExpr, Position>),
    Field(SimpleSpanned<FieldExpr, Position>),
    Assign(SimpleSpanned<AssignmentExpr, Position>),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves an expression that has to be an lvalue.
    ///
    /// # Arguments
    /// - `expr`: the expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The lvalue, or `None` if the expression is not an lvalue or has an error.
    pub(crate) fn resolve_lvalue(
        &mut self,
        expr: SimpleSpanned<Box<Expr>, Position>,
        scope: &Scope<'_>,
    ) -> Option<SimpleSpanned<Box<LValue>, Position>> {
        let span = expr.span;
        let lvalue = match *expr.inner {
            Expr::Assignment(assignment) => self.resolve_assignment(assignment, scope)?,
            // what can't be an lvalue is still resolved, to find the errors in it
            Expr::Binary(binary) => {
                self.report("Binary expression cannot be an lvalue", span);
                self.resolve_binary(binary, scope);
                return None;
            }
            Expr::Unary(unary) => {
                self.report("non-deref unary expression cannot be an lvalue", span);
                self.resolve_unary(unary, scope);
                return None;
            }
            Expr::AddressOf(expr) => {
                self.report("non-deref unary expression cannot be an lvalue", span);
                self.resolve_lvalue(expr, scope);
                return None;
            }
            Expr::Deref(expr) => {
                let pointer = self.resolve_rvalue(expr, scope)?;
                self.deref(*pointer.inner, pointer.span)?
            }
            Expr::Index(index) => self.resolve_index(index, scope)?,
            Expr::Cast(cast) => {
                self.report("Cast expression cannot be an lvalue", span);
                self.resolve_cast(cast, scope);
                return None;
            }
            Expr::Primary(primary) => match primary.inner {
                PrimaryExpr::Literal(literal) => {
                    self.report("Literal expression cannot be an lvalue", span);
                    self.resolve_literal(literal.inner, scope, false);
                    return None;
                }
                PrimaryExpr::Call(call) => {
                    self.report("Call expression cannot be an lvalue", span);
                    self.resolve_call(call, scope);
                    return None;
                }
                PrimaryExpr::Var(var) => self.resolve_var(var, scope)?,
                PrimaryExpr::Parens(expr) => {
                    return self.resolve_lvalue(Spanned { inner: expr.inner, span }, scope);
                }
                PrimaryExpr::Loop(loop_expr) => {
                    let address = self.resolve_loop(loop_expr, scope, true)?;
                    self.deref(address, span)?
                }
                PrimaryExpr::If(if_expr) => {
                    let address = self.resolve_if(if_expr, scope, true)?;
                    self.deref(address, span)?
                }
                PrimaryExpr::Block(block) => {
                    let address = self.resolve_block_expr(block, scope, true)?;
                    self.deref(address, span)?
                }
            },
            Expr::Field(field_expr) => self.resolve_field(field_expr, scope)?,
        };
        Some(Spanned { inner: Box::new(lvalue), span })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
