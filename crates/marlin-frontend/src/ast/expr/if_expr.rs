// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for `if` / `else if` / `else` chains as a primary expression.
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

use crate::ast::BlockExpr;
use crate::ast::TokenIter;
use crate::ast::expr::Expr;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Token;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for one branch of an if expression: an `if` or an `else if`.
pub type IfBranch = tree::IfBranch<Expr, Statement>;

/// AST node for an if expression.
pub type IfExpr = tree::IfExpr<Expr, Statement>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl IfExpr {
    /// Parses an `if` chain.
    ///
    /// IfExpr = "if" Expr BlockExpr ( "else" "if" Expr BlockExpr )* ( "else" BlockExpr )? ;
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside the bodies.
    /// - `expr`: the expression parser, for the conditions and the `result`s of the bodies.
    pub fn parser<'src, I: TokenIter<'src>>(
        statement: parser!(Statement),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        let block = BlockExpr::parser(statement, expr.clone())
            .spanned()
            .boxed();

        let branch = expr
            .map(Box::new)
            .spanned()
            .then(block.clone())
            .map(|(condition, body)| IfBranch { condition, body })
            .spanned();

        let else_ifs = just(Token::Else)
            .ignore_then(just(Token::If))
            .ignore_then(branch.clone())
            .repeated()
            .collect::<Vec<_>>();

        just(Token::If)
            .ignore_then(branch)
            .then(else_ifs)
            .then(
                just(Token::Else)
                    .ignore_then(block)
                    .or_not(),
            )
            .map(|((first, else_ifs), otherwise)| Self {
                branches: std::iter::once(first)
                    .chain(else_ifs)
                    .collect(),
                otherwise,
            })
            .labelled("if")
    }
}

#[cfg(test)]
impl IfBranch {
    /// Generates a random branch.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            condition: zero_spanned(Box::new(Expr::random(rng, depth))),
            body: zero_spanned(BlockExpr::random(rng, depth)),
        }
    }

    /// Appends the tokens of the branch.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(Token::If);
        self.condition.inner.into_tokens(tokens);
        self.body.inner.into_tokens(tokens);
    }
}

#[cfg(test)]
impl IfExpr {
    /// The most branches a random `if` chain has, counting the first `if` but not the `else`.
    const MAX_BRANCHES: usize = 3;

    /// How often a random `if` chain ends in an `else`.
    const ELSE_PROBABILITY: f64 = 0.5;

    /// Generates a random `if` chain.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        let count = rng.random_range(1..=Self::MAX_BRANCHES);
        Self {
            branches: (0..count)
                .map(|_| zero_spanned(IfBranch::random(rng, depth)))
                .collect(),
            otherwise: rng
                .random_bool(Self::ELSE_PROBABILITY)
                .then(|| zero_spanned(BlockExpr::random(rng, depth))),
        }
    }

    /// Appends the tokens of the `if` chain.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        for (i, branch) in self.branches.into_iter().enumerate() {
            if i > 0 {
                tokens.push(Token::Else);
            }
            branch.inner.into_tokens(tokens);
        }
        if let Some(otherwise) = self.otherwise {
            tokens.push(Token::Else);
            otherwise.inner.into_tokens(tokens);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_if_expr.rs"]
mod test;
