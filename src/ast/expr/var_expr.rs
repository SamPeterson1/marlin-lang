// =============================================================================
// Copyright (C) 2026 Sam Peterson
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
use educe::Educe;
#[cfg(test)]
use rand::rngs::StdRng;

use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::rand_identifier;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::ast::unfilled;
use crate::compiler::resolver::ResolvedType;
use crate::compiler::resolver::Ty;
use crate::compiler::resolver::VarId;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a variable expression.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct VarExpr {
    /// The variable's name as written.
    pub name: SimpleSpanned<String, Position>,
    /// Filled in by the resolver: the `VarId` of the declaration the name refers to.
    #[educe(PartialEq(method(unfilled)))]
    pub id: Option<VarId>,
    /// Filled in by the resolver: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<Ty>,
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
            .map(|name: SimpleSpanned<String, Position>| Self { name, id: None, ty: None })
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
        Self { name: zero_spanned(rand_identifier(rng)), id: None, ty: None }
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
