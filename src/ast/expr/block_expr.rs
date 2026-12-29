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
use chumsky::span::SimpleSpanned;
use educe::Educe;
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;

use crate::ast::TokenIter;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::ast::unfilled;
use crate::compiler::resolver::ResolvedType;
use crate::compiler::resolver::Ty;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a block expression.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct BlockExpr {
    /// The statements in the block, in order.
    pub statements: Vec<SimpleSpanned<Statement, Position>>,
    /// Filled in by the type checker: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<Ty>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl BlockExpr {
    /// Parses a block expression.
    ///
    /// BlockExpr = "{" Statement* "}" ;
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside the block.
    pub fn parser<'src, I: TokenIter<'src>>(statement: parser!(Statement)) -> parser!(Self) {
        statement
            .spanned()
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LeftCurly), just(Token::RightCurly))
            .map(|statements| Self { statements, ty: None })
            .labelled("block")
    }
}

#[cfg(test)]
impl BlockExpr {
    /// The most statements a random block has.
    const MAX_STATEMENTS: usize = 3;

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
            ty: None,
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
        tokens.push(Token::RightCurly);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_block_expr.rs"]
mod test;
