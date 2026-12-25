// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for a type.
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
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;
#[cfg(test)]
use rand::seq::IndexedRandom;
#[cfg(test)]
use strum::VariantArray;

use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// A base type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(test, derive(VariantArray))]
pub enum ParsedTypeEnum {
    Integer,
    Double,
    Boolean,
    Char,
    Void,
}

/// AST node for a type.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ParsedType {
    /// The base type, without pointers.
    pub parsed_type: SimpleSpanned<ParsedTypeEnum, Position>,
    /// How many `*`s follow the base type.
    pub pointer_levels: u32,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl ParsedType {
    /// Parses a type: a base type and any pointer levels.
    ///
    /// ParsedType = ( "int" | "double" | "bool" | "char" | "void" ) "*"* ;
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

#[cfg(test)]
impl ParsedTypeEnum {
    /// Generates a random base type.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        *Self::VARIANTS.choose(rng).unwrap()
    }

    /// Appends the tokens of the base type.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(match self {
            Self::Integer => Token::Int,
            Self::Double => Token::Double,
            Self::Boolean => Token::Bool,
            Self::Char => Token::Char,
            Self::Void => Token::Void,
        });
    }
}

#[cfg(test)]
impl ParsedType {
    /// The most `*`s a random type has.
    const MAX_POINTER_LEVELS: u32 = 2;

    /// Generates a random type.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        Self {
            parsed_type: zero_spanned(ParsedTypeEnum::random(rng)),
            pointer_levels: rng.random_range(0..=Self::MAX_POINTER_LEVELS),
        }
    }

    /// Appends the tokens of the type.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.parsed_type
            .inner
            .into_tokens(tokens);
        for _ in 0..self.pointer_levels {
            tokens.push(Token::Star);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_parsed_type.rs"]
mod test;
