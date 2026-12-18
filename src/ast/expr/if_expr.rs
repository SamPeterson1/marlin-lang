// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// `if` / `else if` / `else` chains.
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

use crate::ast::BlockExpr;
use crate::ast::TokenIter;
use crate::ast::expr::Expr;
use crate::ast::statement::Statement;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct IfBranch {
    pub condition: SimpleSpanned<Box<Expr>, Position>,
    pub body: SimpleSpanned<BlockExpr, Position>,
}

/// `if c {} else if c {} ... else {}`: one flat chain, so every body is the same depth for `result`.
#[derive(Clone, Debug, PartialEq)]
pub struct IfExpr {
    /// The `if` branch, then each `else if`, tried in order.
    pub branches: Vec<IfBranch>,
    pub otherwise: Option<SimpleSpanned<BlockExpr, Position>>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl IfExpr {
    pub fn parser<'src, I: TokenIter<'src>>(
        statement: parser!(Statement),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        // if expr block {else if expr block} [else block]
        let block = BlockExpr::parser(statement)
            .spanned()
            .boxed();

        let branch = expr
            .map(Box::new)
            .spanned()
            .then(block.clone())
            .map(|(condition, body)| IfBranch { condition, body });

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
                ty: None,
            })
            .labelled("if expression")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
