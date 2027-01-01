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
use crate::hir::DeclarationStatement;
use crate::hir::HirResolver;
use crate::hir::MaybeTy;
use crate::hir::RValue;
use crate::hir::Scope;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
pub enum Statement {
    Declaration(SimpleSpanned<DeclarationStatement, Position>),
    Expr(SimpleSpanned<Box<RValue>, Position>),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a statement, other than the `result` that ends a block.
    ///
    /// # Arguments
    /// - `statement`: the statement.
    /// - `scope`: the scope of the block it is in, which a declaration is added to.
    ///
    /// # Returns
    /// The statement, or `None` if it is empty, didn't parse or has an error.
    pub(crate) fn resolve_statement(
        &mut self,
        statement: SimpleSpanned<ast::Statement, Position>,
        scope: &mut Scope<'_>,
    ) -> Option<SimpleSpanned<hir::Statement, Position>> {
        let inner = match statement.inner {
            ast::Statement::Declaration(declaration) => {
                hir::Statement::Declaration(self.resolve_declaration(declaration, scope)?)
            }
            ast::Statement::Expr(expr) => {
                let expr = Spanned { inner: Box::new(expr.inner), span: expr.span };
                hir::Statement::Expr(self.resolve_rvalue(expr, scope)?)
            }
            ast::Statement::Result(result) => {
                self.report(
                    "`result` must be the last statement in its block",
                    result.span,
                );
                self.resolve_result(result, scope);
                return None;
            }
            ast::Statement::Empty => return None,
            ast::Statement::Error => {
                scope.poisoned = true;
                // it may have been a `result` for any of the blocks around it
                for (ty, _) in &mut self.block_stack {
                    ty.get_or_insert(MaybeTy::Unknown);
                }
                return None;
            }
        };
        Some(Spanned { inner, span: statement.span })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
