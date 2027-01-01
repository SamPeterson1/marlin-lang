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
use crate::compiler::types::Ty;
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::MaybeTy;
use crate::hir::RValue;
use crate::hir::Scope;
use crate::hir::VarId;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub struct DeclarationStatement {
    pub identifier: SimpleSpanned<String, Position>,
    pub declaration_type: SimpleSpanned<Ty, Position>,
    pub expr: Option<SimpleSpanned<RValue, Position>>,
    pub id: VarId,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a declaration, and adds the variable to the scope.
    ///
    /// # Arguments
    /// - `declaration`: the declaration.
    /// - `scope`: the scope of the block it is in.
    ///
    /// # Returns
    /// The declaration, or `None` if its initializer has an error. The variable is added either way.
    pub(crate) fn resolve_declaration(
        &mut self,
        declaration: SimpleSpanned<ast::DeclarationStatement, Position>,
        scope: &mut Scope<'_>,
    ) -> Option<SimpleSpanned<hir::DeclarationStatement, Position>> {
        let span = declaration.span;
        let declaration = declaration.inner;

        let id = self.id_provider.next_id();
        let declaration_type = self.resolve_type(declaration.declaration_type);

        // the initializer is resolved before the name is declared, so `let i32 x = x` reads the outer `x`
        let expr = declaration.expr.map(|expr| {
            let expr = self.resolve_rvalue(expr, scope)?;
            if declaration_type.inner != MaybeTy::Known(expr.inner.ty) {
                self.report(
                    format!(
                        "Declaration type {:?} is not the same as initialization type {:?}",
                        declaration_type.inner, expr.inner.ty
                    ),
                    expr.span,
                );
            }
            Some(Spanned { inner: *expr.inner, span: expr.span })
        });

        let name = &declaration.identifier.inner;
        if scope
            .vars
            .insert(name.clone(), (id, Some(declaration_type.inner)))
            .is_some()
        {
            self.report(
                format!("`{name}` is already declared in this scope"),
                declaration.identifier.span,
            );
        }

        let expr = match expr {
            Some(expr) => Some(expr?),
            None => None,
        };

        Some(Spanned {
            inner: hir::DeclarationStatement {
                identifier: declaration.identifier,
                declaration_type: Self::spanned_ty(declaration_type)?,
                expr,
                id,
            },
            span,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
