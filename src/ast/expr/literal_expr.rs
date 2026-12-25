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
use educe::Educe;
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

use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::ast::unfilled;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// A literal value.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(LiteralKind), derive(VariantArray)))]
pub enum Literal {
    Int(u64),
    Double(NotNan<f64>),
    Bool(bool),
    Char(char),
    String(String),
}

/// AST node for a literal expression.
#[derive(Debug, Clone, Educe)]
#[educe(PartialEq)]
pub struct LiteralExpr {
    /// The literal itself.
    pub value: SimpleSpanned<Literal, Position>,
    /// Filled in by the type checker: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<ResolvedType>,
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
    /// LiteralExpr = IntLiteral | DoubleLiteral | BoolLiteral | CharLiteral | StringLiteral ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        select! {
            Token::IntLiteral(value) => Literal::Int(value),
            Token::DoubleLiteral(value) => Literal::Double(value),
            Token::BoolLiteral(value) => Literal::Bool(value),
            Token::CharLiteral(value) => Literal::Char(value),
            Token::StringLiteral(value) => Literal::String(value),
        }
        .spanned()
        .map(|value| Self { value, ty: None })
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
    pub fn random(rng: &mut StdRng) -> Self {
        match LiteralKind::VARIANTS
            .choose(rng)
            .unwrap()
        {
            LiteralKind::Int => Self::Int(rng.random()),
            LiteralKind::Double => Self::Double(NotNan::new(rng.random()).unwrap()),
            LiteralKind::Bool => Self::Bool(rng.random()),
            LiteralKind::Char => Self::Char(rng.random()),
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
            Self::Int(value) => Token::IntLiteral(value),
            Self::Double(value) => Token::DoubleLiteral(value),
            Self::Bool(value) => Token::BoolLiteral(value),
            Self::Char(value) => Token::CharLiteral(value),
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
    pub fn random(rng: &mut StdRng) -> Self {
        Self { value: zero_spanned(Literal::random(rng)), ty: None }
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
