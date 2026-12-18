// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// The statements a block is made of.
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

use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::ResultStatement;
use crate::ast::TokenIter;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    Declaration(SimpleSpanned<DeclarationStatement, Position>),
    Result(SimpleSpanned<ResultStatement, Position>),
    Expr(SimpleSpanned<Expr, Position>),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Statement {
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
            .labelled("AST node")
        })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
