// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for 'let' variable declarations.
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
use crate::ast::expr::Expr;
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

/// AST node for a declaration statement.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct DeclarationStatement {
    /// The name being declared.
    pub identifier: SimpleSpanned<String, Position>,
    /// The declared type.
    pub declaration_type: SimpleSpanned<ParsedType, Position>,
    /// The initializer after `=`, if any.
    pub expr: Option<SimpleSpanned<Box<Expr>, Position>>,
    /// Filled in by the resolver: the new variable's `VarId`.
    #[educe(PartialEq(method(unfilled)))]
    pub id: Option<VarId>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl DeclarationStatement {
    /// Parses a variable declaration, without its `;`.
    ///
    /// DeclarationStatement = "let" ParsedType Identifier ( "=" Expr )? ;
    ///
    /// # Arguments
    /// - `expr`: the expression parser, for the initializer.
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        let identifier = select! { Token::Identifier(name) => name }
            .labelled("identifier")
            .spanned();

        let value = expr.map(Box::new).spanned();

        just(Token::Let)
            .ignore_then(ParsedType::parser().spanned())
            .then(identifier)
            .then(
                just(Token::Assignment)
                    .ignore_then(value)
                    .or_not(),
            )
            .map(|((declaration_type, identifier), expr)| Self {
                identifier,
                declaration_type,
                expr,
                id: None,
            })
    }
}

#[cfg(test)]
impl DeclarationStatement {
    /// How often a random declaration has an initializer.
    const INITIALIZER_PROBABILITY: f64 = 0.8;

    /// Generates a random declaration.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            identifier: zero_spanned(rand_identifier(rng)),
            declaration_type: zero_spanned(ParsedType::random(rng)),
            expr: rng
                .random_bool(Self::INITIALIZER_PROBABILITY)
                .then(|| zero_spanned(Box::new(Expr::random(rng, depth)))),
            id: None,
        }
    }

    /// Appends the tokens of the declaration, without its `;`.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(Token::Let);
        self.declaration_type
            .inner
            .into_tokens(tokens);
        tokens.push(Token::Identifier(self.identifier.inner));
        if let Some(expr) = self.expr {
            tokens.push(Token::Assignment);
            expr.inner.into_tokens(tokens);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_declaration_statement.rs"]
mod test;
