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
use rand::seq::IteratorRandom;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

use crate::ast::BlockExpr;
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::ResultStatement;
use crate::ast::TokenIter;
use crate::ast::expr::StructLiteral;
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
    Error,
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
            let expr = Expr::parser(node.clone()).boxed();
            let recovery = Self::recovery_parser(node, expr.clone());

            // if only the `;` is missing, report it and carry on from the same token
            let semicolon = just(Token::Semicolon)
                .ignored()
                .recover_with(via_parser(empty()));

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
            .then_ignore(semicolon)
            .or(just(Token::Semicolon).to(Self::Empty))
            .labelled("statement")
            .recover_with(via_parser(recovery))
        })
    }

    /// Skips a statement that didn't parse. Blocks in it are still parsed, to find the errors in them.
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside the blocks.
    fn recovery_parser<'src, I: TokenIter<'src>>(
        statement: parser!(Self),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        let statement_start = any()
            .filter(Token::starts_statement)
            .ignored();
        let block = BlockExpr::parser(statement)
            .ignored()
            .or(StructLiteral::parser(expr).ignored());
        let skippable_token = none_of([Token::Semicolon, Token::LeftCurly, Token::RightCurly])
            .filter(|token: &Token| !token.starts_statement() && !token.starts_item())
            .ignored();
        let block_or_skippable = block.or(skippable_token);

        statement_start
            .or(block_or_skippable.clone())
            .then(block_or_skippable.repeated())
            .then_ignore(just(Token::Semicolon).or_not())
            .to(Self::Error)
    }
}

#[cfg(test)]
impl StatementKind {
    /// Whether statements of this kind come from valid source.
    fn is_valid(self) -> bool {
        match self {
            Self::Declaration | Self::Result | Self::Expr | Self::Empty => true,
            Self::Error => false,
        }
    }
}

#[cfg(test)]
impl Statement {
    /// Generates a random statement, which is never an `Error`.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        let kind = StatementKind::VARIANTS
            .iter()
            .filter(|kind| kind.is_valid())
            .choose(rng)
            .unwrap();
        match kind {
            StatementKind::Declaration => {
                Self::Declaration(zero_spanned(DeclarationStatement::random(rng, depth)))
            }
            StatementKind::Result => {
                Self::Result(zero_spanned(ResultStatement::random(rng, depth)))
            }
            StatementKind::Expr => Self::Expr(zero_spanned(Expr::random(rng, depth))),
            StatementKind::Empty => Self::Empty,
            StatementKind::Error => unreachable!("not a valid statement"),
        }
    }

    /// Appends the tokens of the statement, including its `;`.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    ///
    /// # Panics
    /// If the statement is an `Error`, which doesn't keep its tokens.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Declaration(declaration) => declaration.inner.into_tokens(tokens),
            Self::Result(result) => result.inner.into_tokens(tokens),
            Self::Expr(expr) => expr.inner.into_tokens(tokens),
            Self::Empty => {}
            Self::Error => panic!("an error statement has no tokens"),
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
