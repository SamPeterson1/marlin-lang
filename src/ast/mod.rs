// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// The syntax tree and its parsers. Every node is exported from here.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

/// The type of a parser over our tokens that yields `$output`: `parser!(Expr)`.
///
/// Only for signatures of the form `fn parser<'src, I: TokenIter<'src>>`, whose `'src` and `I` it uses.
/// Defined above the `mod`s so that they can all see it.
macro_rules! parser {
    ($output:ty) => {
        impl chumsky::Parser<
            'src,
            chumsky::input::IterInput<I, chumsky::span::SimpleSpan<crate::lexer::Position>>,
            $output,
            chumsky::extra::Err<
                chumsky::error::Rich<
                    'src,
                    crate::lexer::Token,
                    chumsky::span::SimpleSpan<crate::lexer::Position>,
                >,
            >,
        > + Clone
        + 'src
    };
}

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

mod declaration_statement;
mod expr;
mod fn_item;
mod parsed_type;
mod result_statement;
mod statement;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

pub use crate::compiler::resolver::VarId;
pub use declaration_statement::DeclarationStatement;
pub use expr::AssignmentExpr;
pub use expr::BinaryExpr;
pub use expr::BinaryOperator;
pub use expr::BlockExpr;
pub use expr::CallExpr;
pub use expr::CastExpr;
pub use expr::Expr;
pub use expr::IfExpr;
pub use expr::IndexExpr;
pub use expr::Literal;
pub use expr::LiteralExpr;
pub use expr::LoopExpr;
pub use expr::PrimaryExpr;
pub use expr::UnaryExpr;
pub use expr::UnaryOperator;
pub use expr::VarExpr;
pub use fn_item::FnItem;
pub use parsed_type::ArrayType;
pub use parsed_type::BasicType;
pub use parsed_type::ParsedType;
pub use result_statement::ResultStatement;
pub use statement::Statement;

use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;

#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a top-level item of a program.
#[derive(Clone, Debug, PartialEq)]
pub enum ProgramItem {
    Fn(FnItem),
}

/// AST node for a whole program.
#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    /// The top-level items, in source order.
    pub items: Vec<SimpleSpanned<ProgramItem, Position>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

/// The token stream every parser reads: the lexer's tokens with their spans.
pub trait TokenIter<'src>: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src {}

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl<'src, I> TokenIter<'src> for I where
    I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
{
}

impl Program {
    /// Parses a whole source file.
    ///
    /// Program = FnItem* ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        FnItem::parser()
            .map(|item| ProgramItem::Fn(item))
            .spanned()
            .repeated()
            .collect()
            .map(|items| Program { items })
    }
}

/// Compares two AST node fields that are filled in later on in the compiler, for the nodes' `PartialEq`.
///
/// # Arguments
/// - `a`, `b`: the fields.
///
/// # Returns
/// Whether both are `None`. Fields that are filled in are never equal.
fn unfilled<T>(a: &Option<T>, b: &Option<T>) -> bool {
    a.is_none() && b.is_none()
}

#[cfg(test)]
impl ProgramItem {
    /// Generates a random item.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self::Fn(FnItem::random(rng, depth))
    }

    /// Appends the tokens of the item.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Fn(item) => item.into_tokens(tokens),
        }
    }
}

#[cfg(test)]
impl Program {
    /// The most items a random program has.
    const MAX_ITEMS: usize = 3;

    /// Generates a random program.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            items: (0..rng.random_range(0..=Self::MAX_ITEMS))
                .map(|_| zero_spanned(ProgramItem::random(rng, depth)))
                .collect(),
        }
    }

    /// Appends the tokens of the program.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        for item in self.items {
            item.inner.into_tokens(tokens);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
pub mod test_utils;

#[cfg(test)]
#[path = "test/test_program.rs"]
mod test;

#[cfg(test)]
#[path = "test/test_fuzz.rs"]
mod test_fuzz;
