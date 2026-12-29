// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Parser and AST node for `while` and `loop` primary expressions.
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
use crate::ast::TokenIter;
use crate::ast::expr::Expr;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::ast::unfilled;
use crate::compiler::resolver::ResolvedType;
use crate::compiler::resolver::Ty;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// AST node for a loop expression.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct LoopExpr {
    /// Checked before each iteration; the loop ends once it is false.
    pub condition: Option<SimpleSpanned<Box<Expr>, Position>>,
    /// The loop body. It is the loop's block itself, not a block of its own, so a `result` in it exits
    /// the loop.
    pub body: SimpleSpanned<BlockExpr, Position>,
    /// The `else` block of a `while`, if any: run when the loop ends because its condition is false, not
    /// because of a `result`. Always `None` for a `loop`.
    pub otherwise: Option<SimpleSpanned<BlockExpr, Position>>,
    /// Filled in by the type checker: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<Ty>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl LoopExpr {
    /// Parses a `while` or `loop` loop.
    ///
    /// LoopExpr = "while" Expr BlockExpr ( "else" BlockExpr )?
    ///          | "loop" BlockExpr ;
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside the blocks.
    /// - `expr`: the expression parser, for a `while` condition.
    pub fn parser<'src, I: TokenIter<'src>>(
        statement: parser!(Statement),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        let block = BlockExpr::parser(statement.clone())
            .spanned()
            .boxed();

        let while_loop = just(Token::While)
            .ignore_then(expr.map(Box::new).spanned())
            .then(block.clone())
            .then(
                just(Token::Else)
                    .ignore_then(block.clone())
                    .or_not(),
            )
            .map(|((condition, body), otherwise)| Self {
                condition: Some(condition),
                body,
                otherwise,
                ty: None,
            })
            .labelled("while loop");

        let infinite_loop = just(Token::Loop)
            .ignore_then(block)
            .map(|body| Self { condition: None, body, otherwise: None, ty: None })
            .labelled("infinite loop");

        choice((while_loop, infinite_loop))
    }
}

#[cfg(test)]
impl LoopExpr {
    /// How often a random loop is a `while` instead of a `loop`.
    const WHILE_PROBABILITY: f64 = 0.5;

    /// How often a random `while` has an `else`.
    const ELSE_PROBABILITY: f64 = 0.5;

    /// Generates a random loop.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        let is_while = rng.random_bool(Self::WHILE_PROBABILITY);
        let has_else = is_while && rng.random_bool(Self::ELSE_PROBABILITY);
        Self {
            condition: is_while.then(|| zero_spanned(Box::new(Expr::random(rng, depth)))),
            body: zero_spanned(BlockExpr::random(rng, depth)),
            otherwise: has_else.then(|| zero_spanned(BlockExpr::random(rng, depth))),
            ty: None,
        }
    }

    /// Appends the tokens of the loop.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self.condition {
            Some(condition) => {
                tokens.push(Token::While);
                condition.inner.into_tokens(tokens);
            }
            None => tokens.push(Token::Loop),
        }
        self.body.inner.into_tokens(tokens);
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
#[path = "test/test_loop_expr.rs"]
mod test;
