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
use crate::hir::Scope;
use crate::hir::VarId;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub struct VarExpr {
    pub name: SimpleSpanned<String, Position>,
    pub id: VarId,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Links a variable to its declaration.
    ///
    /// # Arguments
    /// - `var`: the variable.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The variable, or `None` if it is not declared.
    pub(crate) fn resolve_var(
        &mut self,
        var: SimpleSpanned<ast::VarExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let name = var.inner.name;

        let resolved = scope
            .iter()
            .find_map(|scope| scope.vars.get(&name.inner).copied());

        match resolved {
            Some((id, ty)) => Some(LValue {
                kind: LValueKind::Var(Spanned { inner: VarExpr { name, id }, span: var.span }),
                ty: ty?.known()?,
            }),
            None => {
                if !scope.poisoned {
                    self.report(format!("cannot find variable {}", name.inner), name.span);
                }
                None
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
