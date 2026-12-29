// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for statements.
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
#[cfg(test)]
use rand::seq::IndexedRandom;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::ResultStatement;
use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a statement.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(StatementKind), derive(VariantArray)))]
pub enum Statement {
    Declaration(SimpleSpanned<DeclarationStatement, Position>),
    Result(SimpleSpanned<ResultStatement, Position>),
    Expr(SimpleSpanned<Expr, Position>),
    Empty,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Statement {
    /// Parses a statement, including its `;`. Empty statements are allowed.
    ///
    /// Statement = ( DeclarationStatement | ResultStatement | Expr )? ";" ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        // `node` is the recursive handle passed down to every parser that contains statements
        recursive(|node| {
            let expr = Expr::parser(node).boxed();

            // every statement ends in `;`
            choice((
                DeclarationStatement::parser(expr.clone())
                    .spanned()
                    .map(Self::Declaration),
                ResultStatement::parser(expr.clone())
                    .spanned()
                    .map(Self::Result),
                expr.spanned().map(Self::Expr),
            ))
            .then_ignore(just(Token::Semicolon))
            .or(just(Token::Semicolon).to(Self::Empty))
        })
    }
}

#[cfg(test)]
impl Statement {
    /// Generates a random statement.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        match StatementKind::VARIANTS
            .choose(rng)
            .unwrap()
        {
            StatementKind::Declaration => {
                Self::Declaration(zero_spanned(DeclarationStatement::random(rng, depth)))
            }
            StatementKind::Result => {
                Self::Result(zero_spanned(ResultStatement::random(rng, depth)))
            }
            StatementKind::Expr => Self::Expr(zero_spanned(Expr::random(rng, depth))),
            StatementKind::Empty => Self::Empty,
        }
    }

    /// Appends the tokens of the statement, including its `;`.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Declaration(declaration) => declaration.inner.into_tokens(tokens),
            Self::Result(result) => result.inner.into_tokens(tokens),
            Self::Expr(expr) => expr.inner.into_tokens(tokens),
            Self::Empty => {}
        }
        tokens.push(Token::Semicolon);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_statement.rs"]
mod test;
