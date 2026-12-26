// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for function definitions.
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

use crate::ast::BlockExpr;
use crate::ast::ParsedType;
use crate::ast::TokenIter;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::rand_identifier;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::ast::unfilled;
use crate::compiler::resolver::VarId;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a function definition.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct FnItem {
    /// The function's name.
    pub name: SimpleSpanned<String, Position>,
    /// The parameters in order: each one's name, its `VarId` (filled in by the resolver), and its
    /// declared type.
    #[educe(PartialEq(method(args_unfilled)))]
    pub args: Vec<(
        SimpleSpanned<String, Position>,
        Option<VarId>,
        SimpleSpanned<ParsedType, Position>,
    )>,
    /// The declared return type, after `->`. The body's type must match it.
    pub ret_ty: SimpleSpanned<ParsedType, Position>,
    /// The function body. The `result`s that exit it give the return value.
    pub body: SimpleSpanned<BlockExpr, Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl FnItem {
    /// Parses a function definition.
    ///
    /// FnItem = "fn" Identifier "(" ( param ( "," param )* )? ")" "->" ParsedType BlockExpr ;
    /// param  = Identifier ":" ParsedType ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        just(Token::Fn)
            .ignore_then(
                select! { Token::Identifier(name) => name }
                    .labelled("identifier")
                    .spanned(),
            )
            .then_ignore(just(Token::LeftParen))
            .then(
                select! { Token::Identifier(name) => name }
                    .labelled("identifier")
                    .spanned()
                    .then_ignore(just(Token::Colon))
                    .then(ParsedType::parser().spanned())
                    .map(|(name, ty)| (name, None, ty))
                    .separated_by(just(Token::Comma))
                    .collect(),
            )
            .then_ignore(just(Token::RightParen))
            .then_ignore(just(Token::Arrow))
            .then(ParsedType::parser().spanned())
            .then(BlockExpr::parser(Statement::parser()).spanned())
            .map(|(((name, args), ret_ty), body)| FnItem { name, args, ret_ty, body })
    }
}

/// Compares two argument lists, for `FnItem`'s `PartialEq`.
///
/// # Arguments
/// - `a`, `b`: the argument lists.
///
/// # Returns
/// Whether the names and types are equal. If either VarId's are filled, returns false.
fn args_unfilled(
    a: &[(
        SimpleSpanned<String, Position>,
        Option<VarId>,
        SimpleSpanned<ParsedType, Position>,
    )],
    b: &[(
        SimpleSpanned<String, Position>,
        Option<VarId>,
        SimpleSpanned<ParsedType, Position>,
    )],
) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|((a_name, a_id, a_ty), (b_name, b_id, b_ty))| {
                unfilled(a_id, b_id) && a_name == b_name && a_ty == b_ty
            })
}

#[cfg(test)]
impl FnItem {
    /// The most arguments a random function will generate.
    const MAX_ARGS: usize = 3;

    /// Generates a random function definition.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            name: zero_spanned(rand_identifier(rng)),
            args: (0..rng.random_range(0..=Self::MAX_ARGS))
                .map(|_| {
                    (
                        zero_spanned(rand_identifier(rng)),
                        None,
                        zero_spanned(ParsedType::random(rng)),
                    )
                })
                .collect(),
            ret_ty: zero_spanned(ParsedType::random(rng)),
            body: zero_spanned(BlockExpr::random(rng, depth)),
        }
    }

    /// Appends the tokens of the function definition.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.extend([
            Token::Fn,
            Token::Identifier(self.name.inner),
            Token::LeftParen,
        ]);
        for (i, (name, _, ty)) in self.args.into_iter().enumerate() {
            if i > 0 {
                tokens.push(Token::Comma);
            }
            tokens.extend([Token::Identifier(name.inner), Token::Colon]);
            ty.inner.into_tokens(tokens);
        }
        tokens.extend([Token::RightParen, Token::Arrow]);
        self.ret_ty.inner.into_tokens(tokens);
        self.body.inner.into_tokens(tokens);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_fn_item.rs"]
mod test;
