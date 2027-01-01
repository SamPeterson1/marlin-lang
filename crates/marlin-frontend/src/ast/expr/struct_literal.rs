// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for struct literal.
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
use ordered_float::NotNan;
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;
#[cfg(test)]
use rand::seq::IndexedRandom;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

use crate::ast::Expr;
use crate::ast::ParsedType;
use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::rand_identifier;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct StructLiteral {
    pub ty: SimpleSpanned<String, Position>,
    pub fields: Vec<(
        SimpleSpanned<String, Position>,
        SimpleSpanned<Box<Expr>, Position>,
    )>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl StructLiteral {
    /// Parses a literal.
    ///
    /// An integer literal needs a suffix here, which gives its type.
    ///
    /// StructLiteral = "identifier" "." "{" ( field ( "," field )* )? "}" ;
    /// field = Identifier ":" Expr
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        select! { Token::Identifier(identifier) => identifier}
            .labelled("identifier")
            .spanned()
            .then_ignore(just(Token::Dot))
            .then(
                select! { Token::Identifier(identifier) => identifier}
                    .spanned()
                    .then_ignore(just(Token::Colon))
                    .then(expr.map(Box::new).spanned())
                    .separated_by(just(Token::Comma))
                    .collect()
                    .delimited_by(just(Token::LeftCurly), just(Token::RightCurly)),
            )
            .map(|(name, fields)| StructLiteral { ty: name, fields })
    }
}

#[cfg(test)]
impl StructLiteral {
    /// The most fields a random struct literal has.
    const MAX_FIELDS: usize = 3;

    /// Generates a random literal value.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            ty: zero_spanned(rand_identifier(rng)),
            fields: (0..rng.random_range(0..=Self::MAX_FIELDS))
                .map(|_| {
                    (
                        zero_spanned(rand_identifier(rng)),
                        zero_spanned(Box::new(Expr::random(rng, depth))),
                    )
                })
                .collect(),
        }
    }

    /// Appends the tokens of the literal.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.extend([
            Token::Identifier(self.ty.inner),
            Token::Dot,
            Token::LeftCurly,
        ]);
        for (i, (name, expr)) in self.fields.into_iter().enumerate() {
            if i > 0 {
                tokens.push(Token::Comma);
            }
            tokens.extend([Token::Identifier(name.inner), Token::Colon]);
            expr.inner.into_tokens(tokens);
        }
        tokens.push(Token::RightCurly);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_struct_literal.rs"]
mod test;
