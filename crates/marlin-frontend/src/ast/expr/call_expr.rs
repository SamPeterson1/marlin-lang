// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for the function call primary expression.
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
#[cfg(test)]
use rand::RngExt;
#[cfg(test)]
use rand::rngs::StdRng;

use crate::ast::Expr;
use crate::ast::TokenIter;
#[cfg(test)]
use crate::ast::test_utils::rand_identifier;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Token;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a call expression.
pub type CallExpr = tree::CallExpr<Expr>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl CallExpr {
    /// Parses a function call.
    ///
    /// CallExpr = Identifier "(" ( Expr ( "," Expr )* )? ")" ;
    ///
    /// # Arguments
    /// - `expr`: the expression parser, for the arguments.
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        select! { Token::Identifier(fn_name) => fn_name }
            .spanned()
            .then(
                expr.map(Box::new)
                    .spanned()
                    .separated_by(just(Token::Comma))
                    .collect()
                    .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
            )
            .map(|(fn_name, args)| CallExpr { fn_name, args })
            .labelled("function call")
    }
}

#[cfg(test)]
impl CallExpr {
    /// The most arguments a random call passes.
    const MAX_ARGS: usize = 3;

    /// Generates a random call.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            fn_name: zero_spanned(rand_identifier(rng)),
            args: (0..rng.random_range(0..=Self::MAX_ARGS))
                .map(|_| zero_spanned(Box::new(Expr::random(rng, depth))))
                .collect(),
        }
    }

    /// Appends the tokens of the call.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.extend([Token::Identifier(self.fn_name.inner), Token::LeftParen]);
        for (i, arg) in self.args.into_iter().enumerate() {
            if i > 0 {
                tokens.push(Token::Comma);
            }
            arg.inner.into_tokens(tokens);
        }
        tokens.push(Token::RightParen);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_call_expr.rs"]
mod test;
