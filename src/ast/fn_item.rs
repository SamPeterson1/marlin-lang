// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Function definitions: `fn`.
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

use crate::ast::BlockExpr;
use crate::ast::ParsedType;
use crate::ast::TokenIter;
use crate::ast::VarId;
use crate::ast::statement::Statement;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct FnItem {
    pub name: SimpleSpanned<String, Position>,
    pub args: Vec<(SimpleSpanned<String, Position>, Option<VarId>, ParsedType)>,
    pub ret_ty: ParsedType,
    pub body: BlockExpr,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl FnItem {
    //fn <name> (arg1: ty, arg2: ty)
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        just(Token::Fn)
            .ignore_then(select! { Token::Identifier(name) => name }.spanned())
            .then_ignore(just(Token::LeftParen))
            .then(
                select! { Token::Identifier(name) => name }
                    .spanned()
                    .then_ignore(just(Token::Colon))
                    .then(ParsedType::parser())
                    .map(|(name, ty)| (name, None, ty))
                    .separated_by(just(Token::Comma))
                    .collect(),
            )
            .then_ignore(just(Token::RightParen))
            .then_ignore(just(Token::Arrow))
            .then(ParsedType::parser())
            .then(BlockExpr::parser(Statement::parser()))
            .map(|(((name, args), ret_ty), body)| FnItem { name, args, ret_ty, body })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
