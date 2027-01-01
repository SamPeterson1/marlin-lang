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
use crate::ast::BasicType;
use crate::compiler::types::Ty;
use crate::hir;
use crate::hir::HirResolver;
use crate::hir::MaybeTy;
use crate::hir::Scope;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone)]
/// HIR node for a block expression.
pub struct BlockExpr {
    /// The statements in the block, in order, without its `result`.
    pub statements: Vec<SimpleSpanned<hir::Statement, Position>>,
    /// The `result` at the end of the block, if any. Nothing can come after it.
    pub result: Option<SimpleSpanned<hir::ResultStatement, Position>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl HirResolver<'_> {
    /// Resolves a block that is an expression of its own.
    ///
    /// # Arguments
    /// - `block`: the block.
    /// - `scope`: the scope it is in.
    /// - `require_lvalue`: whether it has to be an lvalue.
    ///
    /// # Returns
    /// The block, or `None` if `resolve_block` returns it. It yields the address of its value if
    /// `require_lvalue` is set.
    pub(crate) fn resolve_block_expr(
        &mut self,
        block: SimpleSpanned<ast::BlockExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
    ) -> Option<hir::RValue> {
        let (block, ty) = self.resolve_block(block, scope, require_lvalue, false)?;
        Some(hir::RValue {
            kind: hir::RValueKind::Block(block),
            ty: self.yielded_type(ty, require_lvalue),
        })
    }

    /// Resolves a block, which is a scope of its own.
    ///
    /// # Arguments
    /// - `block`: the block.
    /// - `scope`: the scope around it.
    /// - `require_lvalue`: whether it has to be an lvalue, so that its `result`s yield addresses.
    /// - `allow_undefined_result`: whether a block that yields a value can end without a `result`.
    ///
    /// # Returns
    /// The block, and the type of its value: not of the address, even if `require_lvalue` is set. `None` if
    /// its type is unknown, its last `result` has an error, or it has to be an lvalue but yields nothing.
    /// Any other statement with an error is reported and left out, as the block's type is still known.
    pub(crate) fn resolve_block(
        &mut self,
        block: SimpleSpanned<ast::BlockExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
        allow_undefined_result: bool,
    ) -> Option<(SimpleSpanned<BlockExpr, Position>, Ty)> {
        self.block_stack
            .push((None, require_lvalue));

        let mut block_scope = Scope {
            poisoned: scope.poisoned,
            vars: HashMap::new(),
            parent: Some(scope),
        };
        let mut statements = block.inner.statements;
        // a `result` in the wrong place is reported as that, and a statement that didn't parse may be one
        let may_have_result = statements.iter().any(|statement| {
            matches!(
                statement.inner,
                ast::Statement::Result(_) | ast::Statement::Error
            )
        });
        let result = match statements.pop() {
            Some(Spanned { inner: ast::Statement::Result(result), .. }) => Some(result),
            Some(last) => {
                statements.push(last);
                None
            }
            None => None,
        };

        let statements = statements
            .into_iter()
            .filter_map(|statement| self.resolve_statement(statement, &mut block_scope))
            .collect();
        let result = result.map(|result| self.resolve_result(result, &block_scope));

        let void_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Void);

        let (result_ty, _) = self.block_stack.pop().unwrap();
        if require_lvalue && result_ty.is_none() {
            self.report("Expression without a value cannot be an lvalue", block.span);
            return None;
        }
        let ty = result_ty.unwrap_or(MaybeTy::Known(void_ty));

        if !allow_undefined_result && !may_have_result && ty != MaybeTy::Known(void_ty) {
            self.report(
                format!("this block yields {ty:?}, so it must end in a `result`"),
                block.span,
            );
        }

        let result = match result {
            Some(result) => Some(result?),
            None => None,
        };

        let block = Spanned { inner: BlockExpr { statements, result }, span: block.span };
        Some((block, ty.known()?))
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
