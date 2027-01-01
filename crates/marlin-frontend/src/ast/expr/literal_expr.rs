// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for literal primary expressions.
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
use rand::seq::IteratorRandom;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

use crate::ast::Expr;
use crate::ast::TokenIter;
use crate::ast::expr::struct_literal::StructLiteral;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// A literal value.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(LiteralKind), derive(VariantArray)))]
pub enum Literal {
    Struct(SimpleSpanned<StructLiteral, Position>),
    Int(u64, IntSuffix),
    Float(NotNan<f64>, FloatSuffix),
    Bool(bool),
    String(String),
}

/// AST node for a literal expression.
#[derive(Debug, Clone, PartialEq)]
pub struct LiteralExpr {
    /// The literal itself.
    pub value: SimpleSpanned<Literal, Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl LiteralExpr {
    /// Parses a literal.
    ///
    /// An integer literal without a suffix is an i32.
    ///
    /// LiteralExpr = IntLiteral | FloatLiteral | BoolLiteral | StringLiteral ;
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        StructLiteral::parser(expr)
            .spanned()
            .map(Literal::Struct)
            .or(select! {
                Token::IntLiteral((value, suffix)) => Literal::Int(value, suffix.unwrap_or(IntSuffix::I32)),
                Token::FloatLiteral((value, suffix)) => Literal::Float(value, suffix),
                Token::BoolLiteral(value) => Literal::Bool(value),
                Token::StringLiteral(value) => Literal::String(value),
            })
            .spanned()
            .map(|value| Self { value })
            .labelled("literal")
    }
}

#[cfg(test)]
impl Literal {
    /// The most characters a random string has.
    const MAX_STRING_LENGTH: usize = 3;

    /// Generates a random literal value.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        match LiteralKind::VARIANTS
            .iter()
            .filter(|kind| depth > 0 || **kind != LiteralKind::Struct)
            .choose(rng)
            .unwrap()
        {
            LiteralKind::Struct => Self::Struct(zero_spanned(StructLiteral::random(rng, depth))),
            LiteralKind::Int => Self::Int(rng.random(), *IntSuffix::VARIANTS.choose(rng).unwrap()),
            LiteralKind::Float => Self::Float(
                NotNan::new(rng.random()).unwrap(),
                *FloatSuffix::VARIANTS
                    .choose(rng)
                    .unwrap(),
            ),
            LiteralKind::Bool => Self::Bool(rng.random()),
            LiteralKind::String => Self::String(
                (0..rng.random_range(0..=Self::MAX_STRING_LENGTH))
                    .map(|_| rng.random::<char>())
                    .collect(),
            ),
        }
    }

    /// Appends the tokens of the literal.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(match self {
            Self::Struct(value) => {
                value.inner.into_tokens(tokens);
                return;
            }
            Self::Int(value, suffix) => Token::IntLiteral((value, Some(suffix))),
            Self::Float(value, suffix) => Token::FloatLiteral((value, suffix)),
            Self::Bool(value) => Token::BoolLiteral(value),
            Self::String(value) => Token::StringLiteral(value),
        });
    }
}

#[cfg(test)]
impl LiteralExpr {
    /// Generates a random literal.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self { value: zero_spanned(Literal::random(rng, depth)) }
    }

    /// Appends the tokens of the literal.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.value.inner.into_tokens(tokens);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_literal_expr.rs"]
mod test;
