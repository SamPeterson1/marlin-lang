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
use crate::hir;
use crate::hir::BlockExpr;
use crate::hir::HirResolver;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::MaybeTy;
use crate::hir::Scope;
use crate::lexer::Position;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub type LoopExpr = tree::LoopExpr<RValue, BlockExpr>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a loop.
    ///
    /// # Arguments
    /// - `loop_expr`: the loop.
    /// - `scope`: the scope it is in.
    /// - `require_lvalue`: whether it has to be an lvalue.
    ///
    /// # Returns
    /// The loop, or `None` if a part of it has an error. It yields the address of its value if
    /// `require_lvalue` is set.
    pub(crate) fn resolve_loop(
        &mut self,
        loop_expr: SimpleSpanned<ast::LoopExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
    ) -> Option<RValue> {
        let span = loop_expr.span;
        let ast::LoopExpr { condition, body, otherwise } = loop_expr.inner;
        let types = self.ctx.type_arena;

        let condition = condition.map(|condition| {
            let condition = self.resolve_rvalue(condition, scope)?;
            let ty = condition.inner.ty;
            if ty != types.basic(BasicType::Boolean) {
                self.report(
                    format!("Loop condition must be of type bool, got {:?}", ty),
                    condition.span,
                );
            }
            Some(condition)
        });

        // reaching the end of the body runs it again, so it doesn't have to end in a `result`
        let (body, mut ty) = match self.resolve_block(body, scope, require_lvalue, true) {
            Some((body, ty)) => (Some(body), MaybeTy::Known(ty)),
            None => (None, MaybeTy::Unknown),
        };

        if ty != MaybeTy::Known(types.basic(BasicType::Void))
            && condition.is_some()
            && otherwise.is_none()
        {
            self.report(
                format!("this `while` yields {ty:?}, so it must have an `else`"),
                span,
            );
        }

        let otherwise = otherwise.map(|otherwise| {
            let else_span = otherwise.span;
            let (otherwise, else_ty) =
                match self.resolve_block(otherwise, scope, require_lvalue, false) {
                    Some((otherwise, else_ty)) => (Some(otherwise), MaybeTy::Known(else_ty)),
                    None => (None, MaybeTy::Unknown),
                };

            if ty != else_ty {
                self.report(
                    format!(
                        "While loop block has type {:?} while else block has type {:?}",
                        ty, else_ty
                    ),
                    else_span,
                );
                ty = MaybeTy::Unknown;
            }
            otherwise
        });

        // only now, so that the blocks are resolved even if the condition isn't
        let condition = match condition {
            Some(condition) => Some(condition?),
            None => None,
        };
        let otherwise = match otherwise {
            Some(otherwise) => Some(otherwise?),
            None => None,
        };

        Some(RValue {
            kind: RValueKind::Loop(Spanned {
                inner: hir::LoopExpr { condition, body: body?, otherwise },
                span,
            }),
            ty: self.yielded_type(ty.known()?, require_lvalue),
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
