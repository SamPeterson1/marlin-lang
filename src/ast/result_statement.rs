// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for `result` statements.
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

use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;
#[cfg(test)]
use rand::rngs::StdRng;

use crate::ast::TokenIter;
use crate::ast::expr::Expr;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a result statement.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultStatement {
    /// How many blocks beyond the nearest one to exit: 0 for `result`, 1 for `result!`, ...
    pub depth: usize,
    /// The value the exited block yields.
    pub expr: SimpleSpanned<Expr, Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl ResultStatement {
    /// Parses a `result` statement, without its `;`.
    ///
    /// `result` and its `!`s are one token, so no space may come between them.
    ///
    /// ResultStatement = Result Expr ;
    ///
    /// # Arguments
    /// - `expr`: the expression parser, for the value.
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        select! { Token::Result(depth) => depth }
            .labelled("result")
            .then(expr.spanned())
            .map(|(depth, expr)| Self { depth, expr })
    }
}

#[cfg(test)]
impl ResultStatement {
    /// Generates a random `result`.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self { depth: 0, expr: zero_spanned(Expr::random(rng, depth)) }
    }

    /// Appends the tokens of the `result`, without its `;`.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(Token::Result(self.depth));
        self.expr.inner.into_tokens(tokens);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_result_statement.rs"]
mod test;
