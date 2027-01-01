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
use crate::hir::HirResolver;
use crate::hir::LValue;
use crate::hir::LValueKind;
use crate::hir::RValue;
use crate::hir::Scope;
use crate::lexer::Position;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// HIR node for an index expression.
pub type IndexExpr = tree::IndexExpr<LValue, RValue>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves an index expression.
    ///
    /// # Arguments
    /// - `index`: the index expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The element, or `None` if the base is not an array or slice lvalue, or either part has an error.
    pub(crate) fn resolve_index(
        &mut self,
        index: SimpleSpanned<ast::IndexExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let span = index.span;
        let base = self.resolve_lvalue(index.inner.base, scope);
        let index = self.resolve_rvalue(index.inner.index, scope);
        if let Some(index) = &index
            && !index.inner.ty.is_integer()
        {
            self.report(
                format!("an index must be an integer, got {:?}", index.inner.ty),
                index.span,
            );
        }

        let base = base?;
        let Some(element_ty) = self
            .ctx
            .type_arena
            .element(base.inner.ty)
        else {
            self.report(
                format!(
                    "cannot index {:?}: it is not an array or a slice",
                    base.inner.ty
                ),
                base.span,
            );
            return None;
        };
        let index = index?;

        Some(LValue {
            kind: LValueKind::Index(Spanned { inner: IndexExpr { base, index }, span }),
            ty: element_ty,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
