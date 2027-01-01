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
use crate::hir::BinaryExpr;
use crate::hir::BlockExpr;
use crate::hir::CallExpr;
use crate::hir::CastExpr;
use crate::hir::HirResolver;
use crate::hir::IfExpr;
use crate::hir::LValue;
use crate::hir::Literal;
use crate::hir::LoopExpr;
use crate::hir::Scope;
use crate::hir::UnaryExpr;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub struct RValue {
    pub kind: RValueKind,
    pub ty: Ty,
}

#[derive(Clone)]
pub enum RValueKind {
    Load(SimpleSpanned<Box<LValue>, Position>),
    AddressOf(SimpleSpanned<Box<LValue>, Position>),
    Literal(SimpleSpanned<Literal, Position>),
    Binary(SimpleSpanned<BinaryExpr, Position>),
    Unary(SimpleSpanned<UnaryExpr, Position>),
    Cast(SimpleSpanned<CastExpr, Position>),
    Call(SimpleSpanned<CallExpr, Position>),
    Block(SimpleSpanned<BlockExpr, Position>),
    If(SimpleSpanned<IfExpr, Position>),
    Loop(SimpleSpanned<LoopExpr, Position>),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves an expression whose value is used. An lvalue is loaded from.
    ///
    /// # Arguments
    /// - `expr`: the expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The value, or `None` if the expression has an error.
    pub(crate) fn resolve_rvalue(
        &mut self,
        expr: SimpleSpanned<Box<Expr>, Position>,
        scope: &Scope<'_>,
    ) -> Option<SimpleSpanned<Box<RValue>, Position>> {
        let span = expr.span;
        let rvalue = match *expr.inner {
            expr @ (Expr::Assignment(_) | Expr::Deref(_) | Expr::Index(_) | Expr::Field(_)) => {
                self.resolve_load(Spanned { inner: Box::new(expr), span }, scope)?
            }
            Expr::Binary(binary) => self.resolve_binary(binary, scope)?,
            Expr::Unary(unary) => self.resolve_unary(unary, scope)?,
            Expr::AddressOf(expr) => {
                let lvalue = self.resolve_lvalue(expr, scope)?;
                self.address_of(lvalue)
            }
            Expr::Cast(cast) => self.resolve_cast(cast, scope)?,
            Expr::Primary(primary) => match primary.inner {
                PrimaryExpr::Literal(literal) => {
                    self.resolve_literal(literal.inner, scope, false)?
                }
                PrimaryExpr::Call(call) => self.resolve_call(call, scope)?,
                var @ PrimaryExpr::Var(_) => {
                    let var = Expr::Primary(Spanned { inner: var, span: primary.span });
                    self.resolve_load(Spanned { inner: Box::new(var), span }, scope)?
                }
                PrimaryExpr::Parens(expr) => {
                    return self.resolve_rvalue(Spanned { inner: expr.inner, span }, scope);
                }
                PrimaryExpr::Loop(loop_expr) => self.resolve_loop(loop_expr, scope, false)?,
                PrimaryExpr::If(if_expr) => self.resolve_if(if_expr, scope, false)?,
                PrimaryExpr::Block(block) => self.resolve_block_expr(block, scope, false)?,
            },
        };
        Some(Spanned { inner: Box::new(rvalue), span })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
