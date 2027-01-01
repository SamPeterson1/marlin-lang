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

pub type IfBranch = tree::IfBranch<RValue, BlockExpr>;
pub type IfExpr = tree::IfExpr<RValue, BlockExpr>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves an if expression.
    ///
    /// # Arguments
    /// - `if_expr`: the if expression.
    /// - `scope`: the scope it is in.
    /// - `require_lvalue`: whether it has to be an lvalue.
    ///
    /// # Returns
    /// The if expression, or `None` if a part of it has an error. It yields the address of its value if
    /// `require_lvalue` is set.
    pub(crate) fn resolve_if(
        &mut self,
        if_expr: SimpleSpanned<ast::IfExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
    ) -> Option<RValue> {
        let span = if_expr.span;
        let types = self.ctx.type_arena;

        // None until the first block is resolved
        let mut ty = None;
        let mut branches = vec![];

        for branch in if_expr.inner.branches {
            let condition = self.resolve_rvalue(branch.inner.condition, scope);
            if let Some(condition) = &condition
                && condition.inner.ty != types.basic(BasicType::Boolean)
            {
                self.report(
                    format!(
                        "If condition must be of type bool, got {:?}",
                        condition.inner.ty
                    ),
                    condition.span,
                );
            }

            let body_span = branch.inner.body.span;
            let (body, body_ty) =
                match self.resolve_block(branch.inner.body, scope, require_lvalue, false) {
                    Some((body, body_ty)) => (Some(body), MaybeTy::Known(body_ty)),
                    None => (None, MaybeTy::Unknown),
                };
            self.check_if_block(&mut ty, body_ty, body_span);

            if let (Some(condition), Some(body)) = (condition, body) {
                branches.push(Some(Spanned {
                    inner: hir::IfBranch { condition, body },
                    span: branch.span,
                }));
            } else {
                branches.push(None);
            }
        }

        let otherwise = if_expr
            .inner
            .otherwise
            .map(|otherwise| {
                let else_span = otherwise.span;
                let (otherwise, else_ty) =
                    match self.resolve_block(otherwise, scope, require_lvalue, false) {
                        Some((otherwise, else_ty)) => (Some(otherwise), MaybeTy::Known(else_ty)),
                        None => (None, MaybeTy::Unknown),
                    };
                self.check_if_block(&mut ty, else_ty, else_span);
                otherwise
            });

        let ty = ty.unwrap_or(MaybeTy::Unknown);
        if ty != MaybeTy::Known(types.basic(BasicType::Void)) && otherwise.is_none() {
            self.report(
                format!("this `if` yields {ty:?}, so it must have an `else`"),
                span,
            );
        }

        let branches = branches
            .into_iter()
            .collect::<Option<Vec<_>>>()?;
        let otherwise = match otherwise {
            Some(otherwise) => Some(otherwise?),
            None => None,
        };

        Some(RValue {
            kind: RValueKind::If(Spanned { inner: hir::IfExpr { branches, otherwise }, span }),
            ty: self.yielded_type(ty.known()?, require_lvalue),
        })
    }

    /// Checks that a block of an `if` has the same type as the ones before it.
    ///
    /// # Arguments
    /// - `ty`: the type of the blocks before it, or None if this is the first. It is set to `block_ty` for the
    ///   first block, and to unknown if the types are different.
    /// - `block_ty`: the block's type.
    /// - `span`: the block's span.
    pub(crate) fn check_if_block(
        &mut self,
        ty: &mut Option<MaybeTy>,
        block_ty: MaybeTy,
        span: SimpleSpan<Position>,
    ) {
        let earlier = *ty.get_or_insert(block_ty);
        if earlier != block_ty {
            self.report(
                format!(
                    "this block yields {block_ty:?}, but an earlier block of the same `if` yields {earlier:?}"
                ),
                span,
            );
            *ty = Some(MaybeTy::Unknown);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
