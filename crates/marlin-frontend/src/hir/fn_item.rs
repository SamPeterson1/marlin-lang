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

use std::collections::HashMap;

use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;

use crate::ast;
use crate::compiler::types::Ty;
use crate::hir;
use crate::hir::BlockExpr;
use crate::hir::HirResolver;
use crate::hir::VarId;
use crate::hir::MaybeTy;
use crate::hir::Scope;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub struct FnItem {
    pub name: SimpleSpanned<String, Position>,
    pub args: Vec<(
        SimpleSpanned<String, Position>,
        SimpleSpanned<Ty, Position>,
        VarId,
    )>,
    pub ret_ty: SimpleSpanned<Ty, Position>,
    pub body: SimpleSpanned<BlockExpr, Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a function definition.
    ///
    /// # Arguments
    /// - `fn_item`: the function.
    ///
    /// # Returns
    /// The function, or `None` if its body has an error.
    pub(super) fn resolve_fn(
        &mut self,
        fn_item: SimpleSpanned<ast::FnItem, Position>,
    ) -> Option<SimpleSpanned<hir::FnItem, Position>> {
        let span = fn_item.span;
        let fn_item = fn_item.inner;

        // all args share one scope around the body (which is a scope of its own, so it can shadow them)
        let mut scope = Scope { poisoned: false, vars: HashMap::new(), parent: None };
        let mut args = vec![];
        for (name, parsed_ty) in fn_item.args {
            let id = self.id_provider.next_id();
            let ty = self.resolve_type(parsed_ty);
            if scope
                .vars
                .insert(name.inner.clone(), (id, Some(ty.inner)))
                .is_some()
            {
                self.report(
                    format!("argument `{}` is declared twice", name.inner),
                    name.span,
                );
            }
            args.push((name, ty, id));
        }

        let ret_ty = self.resolve_type(fn_item.ret_ty);
        let (body, body_ty) = match self.resolve_block(fn_item.body, &scope, false, false) {
            Some((body, body_ty)) => (Some(body), MaybeTy::Known(body_ty)),
            None => (None, MaybeTy::Unknown),
        };

        if body_ty != ret_ty.inner {
            self.report(
                format!(
                    "Function block type {:?} doesn't match its return type {:?}",
                    body_ty, ret_ty.inner
                ),
                ret_ty.span,
            );
        }

        let args = args
            .into_iter()
            .map(|arg| Some((arg.0, Self::spanned_ty(arg.1)?, arg.2)))
            .collect::<Option<Vec<_>>>();

        Some(Spanned {
            inner: hir::FnItem {
                name: fn_item.name,
                args: args?,
                ret_ty: Self::spanned_ty(ret_ty)?,
                body: body?,
            },
            span,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
