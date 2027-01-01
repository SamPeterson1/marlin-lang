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

/// HIR node for an assignment expression.
pub type AssignmentExpr = tree::AssignmentExpr<LValue, RValue>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves an assignment. It is an lvalue: the place assigned to.
    ///
    /// # Arguments
    /// - `assignment`: the assignment.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The assignment, or `None` if the assignee is not an lvalue, the two sides have different types, or
    /// either has an error.
    pub(crate) fn resolve_assignment(
        &mut self,
        assignment: SimpleSpanned<ast::AssignmentExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let span = assignment.span;
        let assignee = self.resolve_lvalue(assignment.inner.assignee, scope);
        let expr = self.resolve_rvalue(assignment.inner.expr, scope);
        let (assignee, expr) = (assignee?, expr?);

        let ty = expr.inner.ty;
        if ty != assignee.inner.ty {
            self.report(
                format!(
                    "Assignee type {:?} is not the same as assignment type {:?}",
                    assignee.inner.ty, ty
                ),
                span,
            );
            return None;
        }

        Some(LValue {
            kind: LValueKind::Assign(Spanned { inner: AssignmentExpr { assignee, expr }, span }),
            ty,
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
