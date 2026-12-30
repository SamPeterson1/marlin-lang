// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for the block primary expression.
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
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;

use crate::ast::ResultStatement;
use crate::ast::TokenIter;
use crate::ast::expr::Expr;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Token;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a block expression.
pub type BlockExpr = tree::BlockExpr<Expr, Statement>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl BlockExpr {
    /// Parses a block expression.
    ///
    /// BlockExpr = "{" Statement* ( ResultStatement ";" )? "}" ;
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside the block.
    /// - `expr`: the expression parser, for the value of the `result`.
    pub fn parser<'src, I: TokenIter<'src>>(
        statement: parser!(Statement),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        let result = ResultStatement::parser(expr)
            .spanned()
            .then_ignore(just(Token::Semicolon));

        statement
            .spanned()
            .repeated()
            .collect::<Vec<_>>()
            .then(result.or_not())
            .delimited_by(just(Token::LeftCurly), just(Token::RightCurly))
            .map(|(statements, result)| Self { statements, result })
            .labelled("block")
    }
}

#[cfg(test)]
impl BlockExpr {
    /// The most statements a random block has, not counting its `result`.
    const MAX_STATEMENTS: usize = 3;

    /// How often a random block ends in a `result`.
    const RESULT_PROBABILITY: f64 = 0.5;

    /// Generates a random block.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            statements: (0..rng.random_range(0..=Self::MAX_STATEMENTS))
                .map(|_| zero_spanned(Statement::random(rng, depth)))
                .collect(),
            result: rng
                .random_bool(Self::RESULT_PROBABILITY)
                .then(|| zero_spanned(ResultStatement::random(rng, depth))),
        }
    }

    /// Appends the tokens of the block.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(Token::LeftCurly);
        for statement in self.statements {
            statement.inner.into_tokens(tokens);
        }
        if let Some(result) = self.result {
            result.inner.into_tokens(tokens);
            tokens.push(Token::Semicolon);
        }
        tokens.push(Token::RightCurly);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_block_expr.rs"]
mod test;
