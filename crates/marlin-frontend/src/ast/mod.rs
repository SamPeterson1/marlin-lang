// =============================================================================
// Copyright (C) 2027 Sam Peterson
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
mod struct_item;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

pub use declaration_statement::DeclarationStatement;
pub use expr::AssignmentExpr;
pub use expr::BinaryExpr;
pub use expr::BinaryOperator;
pub use expr::BlockExpr;
pub use expr::CallExpr;
pub use expr::CastExpr;
pub use expr::Expr;
pub use expr::FieldExpr;
pub use expr::IfExpr;
pub use expr::IndexExpr;
pub use expr::Literal;
pub use expr::LiteralExpr;
pub use expr::LoopExpr;
pub use expr::PrimaryExpr;
pub use expr::StructLiteral;
pub use expr::UnaryExpr;
pub use expr::UnaryOperator;
pub use expr::VarExpr;
pub use fn_item::FnItem;
pub use parsed_type::ArrayType;
pub use parsed_type::BasicType;
pub use parsed_type::ParsedType;
pub use result_statement::ResultStatement;
pub use statement::Statement;
pub use struct_item::StructItem;

use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;
#[cfg(test)]
use rand::seq::IteratorRandom;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::diagnostic::Diagnostic;
use crate::lexer;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a top-level item of a program.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(ProgramItemKind), derive(VariantArray)))]
pub enum ProgramItem {
    Fn(SimpleSpanned<FnItem, Position>),
    Struct(SimpleSpanned<StructItem, Position>),
    /// An item that didn't parse. Its errors have been reported.
    Error,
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
    /// Lexes and parses a source file.
    ///
    /// # Arguments
    /// - `source`: the whole source.
    ///
    /// # Returns
    /// The program, and the errors in no particular order. If there are any, the program is incomplete.
    ///
    /// # Examples
    /// ```ignore
    /// let (program, diagnostics) = Program::parse("fn main() -> i32 { result 0i32; }");
    /// ```
    pub fn parse(source: &str) -> (Self, Vec<Diagnostic>) {
        let (tokens, mut diagnostics) = lexer::lex(source);
        let end = tokens
            .last()
            .map_or(Position { line: 0, char: 0 }, |(_, span)| span.end);
        let end = SimpleSpan { start: end, end, context: () };

        // the parser clones the iterator to backtrack, which for `into_iter` would copy every token left
        let (program, errors) = Self::parser()
            .parse(IterInput::new(tokens.iter().cloned(), end))
            .into_output_errors();
        diagnostics.extend(errors.into_iter().map(Diagnostic::from));

        (
            program.expect("the parser recovers from every error"),
            diagnostics,
        )
    }

    /// Parses a whole program.
    ///
    /// Program = ( FnItem | StructItem )* ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        // after an error, skip to the start of the next item
        let recovery = any()
            .then(
                any()
                    .filter(|token: &Token| !token.starts_item())
                    .repeated(),
            )
            .to(ProgramItem::Error);

        FnItem::parser()
            .spanned()
            .map(ProgramItem::Fn)
            .or(StructItem::parser()
                .spanned()
                .map(ProgramItem::Struct))
            .recover_with(via_parser(recovery))
            .spanned()
            .repeated()
            .collect()
            .map(|items| Program { items })
    }
}

#[cfg(test)]
impl ProgramItemKind {
    /// Whether items of this kind come from valid source.
    fn is_valid(self) -> bool {
        match self {
            Self::Fn | Self::Struct => true,
            Self::Error => false,
        }
    }
}

#[cfg(test)]
impl ProgramItem {
    /// Generates a random item, which is never an `Error`.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        let kind = ProgramItemKind::VARIANTS
            .iter()
            .filter(|kind| kind.is_valid())
            .choose(rng)
            .unwrap();
        match kind {
            ProgramItemKind::Fn => Self::Fn(zero_spanned(FnItem::random(rng, depth))),
            ProgramItemKind::Struct => Self::Struct(zero_spanned(StructItem::random(rng))),
            ProgramItemKind::Error => unreachable!("not a valid item"),
        }
    }

    /// Appends the tokens of the item.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    ///
    /// # Panics
    /// If the item is an `Error`, which doesn't keep its tokens.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Fn(fn_item) => fn_item.inner.into_tokens(tokens),
            Self::Struct(struct_item) => struct_item.inner.into_tokens(tokens),
            Self::Error => panic!("an error item has no tokens"),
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
