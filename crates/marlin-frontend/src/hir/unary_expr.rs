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

use crate::ast;
use crate::ast::BasicType;
use crate::ast::Expr;
use crate::ast::PrimaryExpr;
use crate::ast::UnaryOperator;
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::Scope;
use crate::lexer::Position;
use crate::lexer::Token;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// HIR node for a unary expression.
pub type UnaryExpr = tree::UnaryExpr<RValue>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a unary expression.
    ///
    /// # Arguments
    /// - `unary`: the unary expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The expression, or `None` if the operator does not take the operand's type, or the operand has an
    /// error.
    pub(crate) fn resolve_unary(
        &mut self,
        unary: SimpleSpanned<ast::UnaryExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = unary.span;
        let ast::UnaryExpr { operator, expr } = unary.inner;

        let expr_span = expr.span;
        let expr = match *expr.inner {
            Expr::Primary(Spanned { inner: PrimaryExpr::Literal(literal), .. })
                if operator.inner == UnaryOperator::Negative =>
            {
                let literal = self.resolve_literal(literal.inner, scope, true)?;
                Spanned { inner: Box::new(literal), span: expr_span }
            }
            expr => {
                self.resolve_rvalue(Spanned { inner: Box::new(expr), span: expr_span }, scope)?
            }
        };
        let operand = expr.inner.ty;

        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        let allowed = match operator.inner {
            UnaryOperator::Negative => {
                operand.is_float() || (operand.is_integer() && !operand.is_unsigned())
            }
            // logical only: on an integer, MIR's Not would be bitwise
            UnaryOperator::Not => operand == bool_ty,
            UnaryOperator::BitwiseNot => operand.is_integer(),
        };

        if !allowed {
            self.report(
                format!(
                    "`{}` does not take {operand:?}",
                    Token::from(operator.inner)
                ),
                span,
            );
            return None;
        }

        Some(RValue {
            kind: RValueKind::Unary(Spanned { inner: hir::UnaryExpr { operator, expr }, span }),
            ty: operand,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
