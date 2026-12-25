// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for the `alloc` primary expression.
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
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;

use crate::ast::ParsedType;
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

/// AST node for an alloc expression.
#[derive(Debug, Clone, Educe)]
#[educe(PartialEq)]
pub struct AllocExpr {
    /// The element type to allocate.
    pub alloc_ty: SimpleSpanned<ParsedType, Position>,
    /// How many elements to allocate.
    pub size: SimpleSpanned<u64, Position>,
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

impl AllocExpr {
    /// Parses an array allocation.
    ///
    /// AllocExpr = "alloc" ParsedType "[" IntLiteral "]" ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        just(Token::Alloc)
            .ignore_then(
                ParsedType::parser().spanned().then(
                    select! { Token::IntLiteral(value) => value }
                        .labelled("integer literal")
                        .spanned()
                        .delimited_by(just(Token::LeftSquare), just(Token::RightSquare)),
                ),
            )
            .map(|(alloc_ty, size)| AllocExpr { alloc_ty, size, ty: None })
            .labelled("alloc")
    }
}

#[cfg(test)]
impl AllocExpr {
    /// Generates a random allocation.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        Self {
            alloc_ty: zero_spanned(ParsedType::random(rng)),
            size: zero_spanned(rng.random()),
            ty: None,
        }
    }

    /// Appends the tokens of the allocation.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(Token::Alloc);
        self.alloc_ty.inner.into_tokens(tokens);
        tokens.extend([
            Token::LeftSquare,
            Token::IntLiteral(self.size.inner),
            Token::RightSquare,
        ]);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_alloc_expr.rs"]
mod test;
