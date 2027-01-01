// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for struct definitions.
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

use crate::ast::ParsedType;
use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::rand_identifier;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a struct definition.
#[derive(Clone, Debug, PartialEq)]
pub struct StructItem {
    /// The struct's name.
    pub name: SimpleSpanned<String, Position>,
    /// The fields in order: each one's name and its declared type.
    pub fields: Vec<(
        SimpleSpanned<String, Position>,
        SimpleSpanned<ParsedType, Position>,
    )>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl StructItem {
    /// Parses a struct definition.
    ///
    /// StructItem = "struct" Identifier "{" ( field ( "," field )* )? "}" ;
    /// field  = Identifier ":" ParsedType ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        just(Token::Struct)
            .ignore_then(
                select! { Token::Identifier(name) => name }
                    .labelled("identifier")
                    .spanned(),
            )
            .then_ignore(just(Token::LeftCurly))
            .then(
                select! { Token::Identifier(name) => name }
                    .labelled("identifier")
                    .spanned()
                    .then_ignore(just(Token::Colon))
                    .then(ParsedType::parser().spanned())
                    .separated_by(just(Token::Comma))
                    .collect(),
            )
            .then_ignore(just(Token::RightCurly))
            .map(|(name, fields)| StructItem { name, fields })
    }
}

#[cfg(test)]
impl StructItem {
    /// The most fields a random struct will generate.
    const MAX_FIELDS: usize = 3;

    /// Generates a random struct definition.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        Self {
            name: zero_spanned(rand_identifier(rng)),
            fields: (0..rng.random_range(0..=Self::MAX_FIELDS))
                .map(|_| {
                    (
                        zero_spanned(rand_identifier(rng)),
                        zero_spanned(ParsedType::random(rng)),
                    )
                })
                .collect(),
        }
    }

    /// Appends the tokens of the struct definition.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.extend([
            Token::Struct,
            Token::Identifier(self.name.inner),
            Token::LeftCurly,
        ]);
        for (i, (name, ty)) in self.fields.into_iter().enumerate() {
            if i > 0 {
                tokens.push(Token::Comma);
            }
            tokens.extend([Token::Identifier(name.inner), Token::Colon]);
            ty.inner.into_tokens(tokens);
        }
        tokens.push(Token::RightCurly);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_struct_item.rs"]
mod test;
