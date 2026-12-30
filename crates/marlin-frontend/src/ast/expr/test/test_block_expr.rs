// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the block expression parser.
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

use super::BlockExpr;
use crate::ast::ResultStatement;
use crate::ast::Statement;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::expr;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::statement;
use crate::ast::test_utils::token;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

#[test]
fn test_block_expr() {
    // the span of a `result` ends before its `;`
    let result = |start| {
        let expr = boxed_var("a", start + 7);
        at(ResultStatement { depth: 0, expr }, start, start + 7)
    };

    let cases = [
        ("{}", vec![], None),
        (
            "{;;}",
            vec![at(Statement::Empty, 2, 2), at(Statement::Empty, 3, 3)],
            None,
        ),
        ("{result a;}", vec![], Some(result(2))),
        (
            "{;result a;}",
            vec![at(Statement::Empty, 2, 2)],
            Some(result(3)),
        ),
    ];

    for (source, statements, result) in cases {
        assert_eq!(
            parse(BlockExpr::parser(statement(), expr()), source),
            Ok(BlockExpr { statements, result }),
            "{source}"
        );
    }
}

#[test]
fn test_block_expr_errors() {
    let cases = [
        (";}", at(Token::Semicolon, 1, 1), label("block")),
        ("{;)", at(Token::RightParen, 3, 3), token(Token::RightCurly)),
        ("{;)", at(Token::RightParen, 3, 3), label("result")),
        (
            "{result a}",
            at(Token::RightCurly, 10, 10),
            token(Token::Semicolon),
        ),
        // nothing can come after a `result`, not even an empty statement
        (
            "{result a;;}",
            at(Token::Semicolon, 11, 11),
            token(Token::RightCurly),
        ),
        (
            "{result a; result a;}",
            at(Token::Result(0), 12, 17),
            token(Token::RightCurly),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(
            BlockExpr::parser(statement(), expr()),
            source,
            found,
            expected,
        );
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
