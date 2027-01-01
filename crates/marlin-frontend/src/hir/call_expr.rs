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
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::MaybeTy;
use crate::hir::Scope;
use crate::lexer::Position;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub type CallExpr = tree::CallExpr<RValue>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a call.
    ///
    /// # Arguments
    /// - `call`: the call.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The call, or `None` if the function doesn't exist or an argument has an error.
    pub(crate) fn resolve_call(
        &mut self,
        call: SimpleSpanned<ast::CallExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = call.span;
        let ast::CallExpr { fn_name, args } = call.inner;

        let Some(fn_type) = self
            .fn_types
            .get(&fn_name.inner)
            .cloned()
        else {
            if !self.has_unparsed_item {
                self.report(
                    format!("Attempted to call fn {} that doesn't exist", fn_name.inner),
                    fn_name.span,
                );
            }
            for arg in args {
                self.resolve_rvalue(arg, scope);
            }
            return None;
        };

        if args.len() != fn_type.arg_types.len() {
            self.report(
                format!(
                    "wrong number of arguments for `{}`: expected {}, got {}",
                    fn_name.inner,
                    fn_type.arg_types.len(),
                    args.len()
                ),
                span,
            );
        }

        let args: Vec<_> = args
            .into_iter()
            .enumerate()
            .map(|(i, arg)| {
                let arg = self.resolve_rvalue(arg, scope)?;
                // there is no type to check if there are too many arguments
                if let Some(arg_ty) = fn_type.arg_types.get(i)
                    && MaybeTy::Known(arg.inner.ty) != *arg_ty
                {
                    self.report(
                        format!(
                            "argument {} of `{}` must be {arg_ty:?}, got {:?}",
                            i + 1,
                            fn_name.inner,
                            arg.inner.ty
                        ),
                        arg.span,
                    );
                }
                Some(arg)
            })
            .collect();
        let args = args
            .into_iter()
            .collect::<Option<Vec<_>>>()?;

        Some(RValue {
            kind: RValueKind::Call(Spanned { inner: hir::CallExpr { fn_name, args }, span }),
            ty: fn_type.ret_ty.known()?,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
