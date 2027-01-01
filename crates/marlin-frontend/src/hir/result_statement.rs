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
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::MaybeTy;
use crate::hir::RValue;
use crate::hir::Scope;
use crate::lexer::Position;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub type ResultStatement = tree::ResultStatement<RValue>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a `result`, and records its type for the block it exits.
    ///
    /// # Arguments
    /// - `result`: the `result`.
    /// - `scope`: the scope of the block it is in.
    ///
    /// # Returns
    /// The `result`, or `None` if there is no block to exit or its value has an error. It yields the address
    /// of its value if the block it exits has to be an lvalue.
    pub(crate) fn resolve_result(
        &mut self,
        result: SimpleSpanned<ast::ResultStatement, Position>,
        scope: &Scope<'_>,
    ) -> Option<SimpleSpanned<hir::ResultStatement, Position>> {
        let span = result.span;
        let ast::ResultStatement { depth, expr } = result.inner;

        let Some(index) = self
            .block_stack
            .len()
            .checked_sub(depth + 1)
        else {
            self.report(
                format!("result{} has no block to exit", "!".repeat(depth)),
                span,
            );
            self.resolve_rvalue(expr, scope);
            return None;
        };

        let (_, require_lvalue) = self.block_stack[index];

        let typed_result = if require_lvalue {
            let lvalue = self.resolve_lvalue(expr, scope);
            lvalue.map(|lvalue| {
                let (span, ty) = (lvalue.span, lvalue.inner.ty);
                let address = Box::new(self.address_of(lvalue));
                (Spanned { inner: address, span }, ty)
            })
        } else {
            let rvalue = self.resolve_rvalue(expr, scope);
            rvalue.map(|rvalue| {
                let ty = rvalue.inner.ty;
                (rvalue, ty)
            })
        };

        let (expr, ty) = match typed_result {
            Some((expr, ty)) => (Some(expr), MaybeTy::Known(ty)),
            None => (None, MaybeTy::Unknown),
        };

        match self.block_stack[index].0 {
            None => {
                self.block_stack[index].0 = Some(ty);
            }
            Some(earlier) => {
                if earlier != ty {
                    self.report(
                        format!(
                            "this result yields {ty:?}, but an earlier result for the same block yields {earlier:?}"
                        ),
                        span,
                    );
                    self.block_stack[index].0 = Some(MaybeTy::Unknown);
                }
            }
        }

        Some(Spanned { inner: hir::ResultStatement { depth, expr: expr? }, span })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
