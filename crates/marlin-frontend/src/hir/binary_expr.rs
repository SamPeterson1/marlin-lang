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

use chumsky::span::SimpleSpan;
use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;

use crate::ast;
use crate::ast::BasicType;
use crate::ast::BinaryOperator;
use crate::compiler::types::Ty;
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

/// HIR node for a binary expression.
pub type BinaryExpr = tree::BinaryExpr<RValue>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a binary expression.
    ///
    /// # Arguments
    /// - `binary`: the binary expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The expression, or `None` if the operator does not take the operands' types, they have different
    /// types, or either has an error.
    pub(crate) fn resolve_binary(
        &mut self,
        binary: SimpleSpanned<ast::BinaryExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = binary.span;
        let ast::BinaryExpr { left, operator, right } = binary.inner;

        let left = self.resolve_rvalue(left, scope);
        let right = self.resolve_rvalue(right, scope);
        let (left, right) = (left?, right?);
        let ty = self.check_binary(operator.inner, left.inner.ty, right.inner.ty, span)?;

        Some(RValue {
            kind: RValueKind::Binary(Spanned { inner: BinaryExpr { left, operator, right }, span }),
            ty,
        })
    }

    /// Checks the operand types of a binary operator.
    ///
    /// # Arguments
    /// - `operator`: the operator.
    /// - `left`: the type of the left operand.
    /// - `right`: the type of the right operand.
    /// - `span`: the binary expression's span.
    ///
    /// # Returns
    /// The type the operator yields, or `None` if it does not take `left`, or `right` is a different type.
    pub(crate) fn check_binary(
        &mut self,
        operator: BinaryOperator,
        left: Ty,
        right: Ty,
        span: SimpleSpan<Position>,
    ) -> Option<Ty> {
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
            self.report(
                format!("`{}` does not take {left:?}", Token::from(operator)),
                span,
            );
            return None;
        }
        if right != left {
            self.report(
                format!(
                    "both sides of `{}` must have the same type: left is {left:?}, right is {right:?}",
                    Token::from(operator)
                ),
                span,
            );
            return None;
        }

        Some(if compares { bool_ty } else { left })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
