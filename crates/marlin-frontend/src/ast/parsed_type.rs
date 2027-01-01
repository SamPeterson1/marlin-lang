// =============================================================================
// Copyright (C) 2027 Sam Peterson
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
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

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

/// A base type.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(test, derive(VariantArray))]
pub enum BasicType {
    I8,
    U8,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
    Boolean,
    Void,
}

/// AST node for an array type.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ArrayType {
    /// The element type.
    pub ty: SimpleSpanned<Box<ParsedType>, Position>,
    /// How many elements the array has.
    pub size: u64,
}

/// AST node for a type.
#[derive(Clone, PartialEq, Eq, Debug)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(ParsedTypeKind), derive(VariantArray)))]
pub enum ParsedType {
    Struct(SimpleSpanned<String, Position>),
    Basic(BasicType),
    /// Holds the type pointed to.
    Ptr(SimpleSpanned<Box<ParsedType>, Position>),
    /// Holds the element type.
    Slice(SimpleSpanned<Box<ParsedType>, Position>),
    Array(ArrayType),
}

/// What can go before a type to make another type, for `ParsedType::parser`.
#[derive(Clone, Copy)]
enum TypePrefix {
    Ptr,
    Slice,
    /// Holds the array's size.
    Array(u64),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl ParsedType {
    /// Parses a type: any number of prefixes and a base type.
    ///
    /// Each prefix applies to the whole type after it, so `[3]*i32` is an array of pointers, and
    /// `*[3]i32` is a pointer to an array.
    ///
    /// ParsedType = prefix* ( basic | Identifier ) ;
    /// prefix     = "*" | "[" "]" | "[" IntLiteral "]" ;
    /// basic      = "i8" | "u8" | "i32" | "u32" | "i64" | "u64" | "f32" | "f64" | "bool" | "void" ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        let basic = select! {
            Token::I8 => BasicType::I8,
            Token::U8 => BasicType::U8,
            Token::I64 => BasicType::I64,
            Token::I32 => BasicType::I32,
            Token::U32 => BasicType::U32,
            Token::U64 => BasicType::U64,
            Token::F32 => BasicType::F32,
            Token::F64 => BasicType::F64,
            Token::Bool => BasicType::Boolean,
            Token::Void => BasicType::Void,
        }
        .map(Self::Basic);

        let struct_name = select! { Token::Identifier(name) => name }
            .spanned()
            .map(Self::Struct);

        let base = basic.or(struct_name).labelled("type");

        let brackets = select! { Token::IntLiteral((size, None)) => size }
            .labelled("integer literal")
            .or_not()
            .delimited_by(just(Token::LeftSquare), just(Token::RightSquare))
            .map(|size| size.map_or(TypePrefix::Slice, TypePrefix::Array));

        let prefix = just(Token::Star)
            .to(TypePrefix::Ptr)
            .or(brackets);

        prefix
            .repeated()
            .foldr_with(base.map(Box::new).spanned(), |prefix, ty, extra| Spanned {
                inner: Box::new(match prefix {
                    TypePrefix::Ptr => Self::Ptr(ty),
                    TypePrefix::Slice => Self::Slice(ty),
                    TypePrefix::Array(size) => Self::Array(ArrayType { ty, size }),
                }),
                span: extra.span(),
            })
            .map(|ty| *ty.inner)
            .labelled("type")
    }
}

#[cfg(test)]
impl BasicType {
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
            Self::I8 => Token::I8,
            Self::U8 => Token::U8,
            Self::I32 => Token::I32,
            Self::U32 => Token::U32,
            Self::I64 => Token::I64,
            Self::U64 => Token::U64,
            Self::F32 => Token::F32,
            Self::F64 => Token::F64,
            Self::Boolean => Token::Bool,
            Self::Void => Token::Void,
        });
    }
}

#[cfg(test)]
impl ParsedType {
    /// The most prefixes a random type has.
    const MAX_PREFIXES: u32 = 3;

    /// Generates a random type.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        let mut ty = Self::Basic(BasicType::random(rng));
        for _ in 0..rng.random_range(0..=Self::MAX_PREFIXES) {
            ty = match ParsedTypeKind::VARIANTS
                .choose(rng)
                .unwrap()
            {
                // not a prefix, so the type stays as it is
                ParsedTypeKind::Basic => ty,
                ParsedTypeKind::Ptr => Self::Ptr(zero_spanned(Box::new(ty))),
                ParsedTypeKind::Slice => Self::Slice(zero_spanned(Box::new(ty))),
                ParsedTypeKind::Array => {
                    Self::Array(ArrayType { ty: zero_spanned(Box::new(ty)), size: rng.random() })
                }
                ParsedTypeKind::Struct => Self::Struct(zero_spanned(rand_identifier(rng))),
            };
        }
        ty
    }

    /// Appends the tokens of the type.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Basic(basic) => basic.into_tokens(tokens),
            Self::Ptr(ty) => {
                tokens.push(Token::Star);
                ty.inner.into_tokens(tokens);
            }
            Self::Slice(ty) => {
                tokens.extend([Token::LeftSquare, Token::RightSquare]);
                ty.inner.into_tokens(tokens);
            }
            Self::Array(array) => {
                tokens.extend([
                    Token::LeftSquare,
                    Token::IntLiteral((array.size, None)),
                    Token::RightSquare,
                ]);
                array.ty.inner.into_tokens(tokens);
            }
            Self::Struct(identifier) => tokens.push(Token::Identifier(identifier.inner)),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_parsed_type.rs"]
mod test;
