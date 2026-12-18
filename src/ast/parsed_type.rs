// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Types as written in source, before they are resolved.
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
use serde::Serialize;

use crate::ast::TokenIter;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParsedTypeEnum {
    Integer,
    Double,
    Boolean,
    Char,
    Void,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ParsedType {
    pub parsed_type: SimpleSpanned<ParsedTypeEnum, Position>,
    pub pointer_levels: u32,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl ParsedType {
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        select! {
            Token::Int => ParsedTypeEnum::Integer,
            Token::Double => ParsedTypeEnum::Double,
            Token::Bool => ParsedTypeEnum::Boolean,
            Token::Char => ParsedTypeEnum::Char,
            Token::Void => ParsedTypeEnum::Void,
        }
        .spanned()
        .then(just(Token::Star).repeated().count())
        .map(|(parsed_type, star_count)| Self { parsed_type, pointer_levels: star_count as u32 })
        .labelled("type")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
