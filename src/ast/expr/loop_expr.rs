// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Loops: `for`, `while` and `loop`.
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
pub struct LoopExpr {
    pub initial: Option<SimpleSpanned<Box<Statement>, Position>>,
    pub condition: Option<SimpleSpanned<Box<Expr>, Position>>,
    pub increment: Option<SimpleSpanned<Box<Statement>, Position>>,
    pub body: SimpleSpanned<BlockExpr, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl LoopExpr {
    pub fn parser<'src, I: TokenIter<'src>>(
        statement: parser!(Statement),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        //for ([initialization]; [condition]; [increment]) { body }
        //while condition { body }
        //loop { body }
        let body = BlockExpr::parser(statement.clone())
            .spanned()
            .boxed();

        let condition = expr.clone().map(Box::new).spanned();

        let increment = expr
            .clone()
            .spanned()
            .map(Statement::Expr)
            .map(Box::new)
            .spanned();

        // a node brings its own `;`, so without one the `;` stands alone
        let initial = choice((
            statement
                .map(Box::new)
                .spanned()
                .map(Some),
            just(Token::Semicolon).to(None),
        ));

        let for_header = initial
            .then(condition.clone().or_not())
            .then_ignore(just(Token::Semicolon))
            .then(increment.or_not())
            .delimited_by(just(Token::LeftParen), just(Token::RightParen));

        let for_loop = just(Token::For)
            .ignore_then(for_header)
            .then(body.clone())
            .map(|(((initial, condition), increment), body)| Self {
                initial,
                condition,
                increment,
                body,
                ty: None,
            });

        let while_loop = just(Token::While)
            .ignore_then(condition)
            .then(body.clone())
            .map(|(condition, body)| Self {
                initial: None,
                condition: Some(condition),
                increment: None,
                body,
                ty: None,
            });

        let infinite_loop = just(Token::Loop)
            .ignore_then(body)
            .map(|body| Self {
                initial: None,
                condition: None,
                increment: None,
                body,
                ty: None,
            });

        choice((for_loop, while_loop, infinite_loop)).labelled("loop")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
