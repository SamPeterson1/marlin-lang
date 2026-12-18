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

pub use declaration_statement::DeclarationStatement;
pub use expr::AllocExpr;
pub use expr::AssignmentExpr;
pub use expr::BinaryExpr;
pub use expr::BinaryOperator;
pub use expr::BlockExpr;
pub use expr::CallExpr;
pub use expr::Expr;
pub use expr::IfExpr;
pub use expr::Literal;
pub use expr::LiteralExpr;
pub use expr::LoopExpr;
pub use expr::PrimaryExpr;
pub use expr::UnaryExpr;
pub use expr::UnaryOperator;
pub use expr::VarExpr;
pub use expr::VarId;
pub use fn_item::FnItem;
pub use parsed_type::ParsedType;
pub use parsed_type::ParsedTypeEnum;
pub use result_statement::ResultStatement;
pub use statement::Statement;

use chumsky::prelude::*;

use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum ProgramItem {
    Fn(FnItem),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Program {
    pub items: Vec<ProgramItem>,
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
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        FnItem::parser()
            .map(|item| ProgramItem::Fn(item))
            .repeated()
            .collect()
            .map(|items| Program { items })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
