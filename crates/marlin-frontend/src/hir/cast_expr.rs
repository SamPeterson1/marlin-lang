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
use crate::compiler::types::ResolvedType;
use crate::compiler::types::Ty;
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::Scope;
use crate::lexer::Position;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub type CastExpr = tree::CastExpr<RValue, Ty>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a cast.
    ///
    /// # Arguments
    /// - `cast`: the cast.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The cast, or `None` if the value has an error.
    pub(crate) fn resolve_cast(
        &mut self,
        cast: SimpleSpanned<ast::CastExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = cast.span;
        let cast_ty = self.resolve_type(cast.inner.cast_ty);
        let expr = self.resolve_rvalue(cast.inner.expr, scope)?;
        self.check_cast(expr.inner.ty, cast_ty.inner.known()?, span);

        Some(RValue {
            ty: cast_ty.inner.known()?,
            kind: RValueKind::Cast(Spanned {
                inner: hir::CastExpr { expr, cast_ty: Self::spanned_ty(cast_ty)? },
                span,
            }),
        })
    }

    /// Checks that a type can be cast to another: a number to a number, an integer to a pointer or back, or
    /// a pointer to an array to a pointer to a slice of the same elements.
    ///
    /// # Arguments
    /// - `expr_ty`: the type to cast from.
    /// - `cast_ty`: the type to cast to.
    /// - `span`: the cast's span.
    pub(crate) fn check_cast(&mut self, expr_ty: Ty, cast_ty: Ty, span: SimpleSpan<Position>) {
        let is_number = |ty: Ty| ty.is_integer() || ty.is_float();
        let is_address = match (&*expr_ty, &*cast_ty) {
            (_, ResolvedType::Ptr(_)) if expr_ty.is_integer() => true,
            (ResolvedType::Ptr(_), _) if cast_ty.is_integer() => true,
            _ => false,
        };
        if is_address || (is_number(expr_ty) && is_number(cast_ty)) {
            return;
        }

        let expr_base_ty = if let ResolvedType::Ptr(ty) = *expr_ty
            && let ResolvedType::Array(ty) = &*ty
        {
            ty.ty
        } else {
            self.report(format!("cannot cast {expr_ty:?} to {cast_ty:?}"), span);
            return;
        };

        let cast_base_ty = if let ResolvedType::Ptr(ty) = *cast_ty
            && let ResolvedType::Slice(ty) = *ty
        {
            ty
        } else {
            self.report(format!("cannot cast {expr_ty:?} to {cast_ty:?}"), span);
            return;
        };

        if expr_base_ty != cast_base_ty {
            self.report(
                format!(
                    "cannot cast {expr_ty:?} to {cast_ty:?}: their elements have different types"
                ),
                span,
            );
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
