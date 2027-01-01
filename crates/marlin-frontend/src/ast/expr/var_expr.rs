// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for the variable primary expression.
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
use rand::rngs::StdRng;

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

/// AST node for a variable expression.
#[derive(Clone, Debug, PartialEq)]
pub struct VarExpr {
    /// The variable's name as written.
    pub name: SimpleSpanned<String, Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl VarExpr {
    /// Parses a use of a variable.
    ///
    /// VarExpr = Identifier ;
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        select! { Token::Identifier(name) => name }
            .spanned()
            .map(|name: SimpleSpanned<String, Position>| Self { name })
            .labelled("variable")
    }
}

#[cfg(test)]
impl VarExpr {
    /// Generates a random use of a variable.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        Self { name: zero_spanned(rand_identifier(rng)) }
    }

    /// Appends the tokens of the variable.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(Token::Identifier(self.name.inner));
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_var_expr.rs"]
mod test;
