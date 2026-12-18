// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Variable declarations: `let`.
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

use crate::ast::ParsedType;
use crate::ast::TokenIter;
use crate::ast::VarId;
use crate::ast::expr::Expr;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct DeclarationStatement {
    pub identifier: SimpleSpanned<String, Position>,
    pub declaration_type: SimpleSpanned<ParsedType, Position>,
    pub expr: Option<SimpleSpanned<Box<Expr>, Position>>,
    pub id: Option<VarId>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl DeclarationStatement {
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        // let type identifier [= expr]
        let identifier = select! { Token::Identifier(name) => name }
            .labelled("identifier")
            .spanned();

        let value = expr.map(Box::new).spanned();

        just(Token::Let)
            .ignore_then(ParsedType::parser().spanned())
            .then(identifier)
            .then(
                just(Token::Assignment)
                    .ignore_then(value)
                    .or_not(),
            )
            .map(|((declaration_type, identifier), expr)| Self {
                identifier,
                declaration_type,
                expr,
                id: None,
            })
            .labelled("declaration")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
