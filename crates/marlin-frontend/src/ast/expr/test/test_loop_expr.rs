// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the loop expression parser.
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

use super::LoopExpr;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::empty_block;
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
fn test_loop_expr() {
    let cases = [
        ("while a {}", Some(boxed_var("a", 7)), empty_block(9), None),
        (
            "while a {} else {}",
            Some(boxed_var("a", 7)),
            empty_block(9),
            Some(empty_block(17)),
        ),
        ("loop {}", None, empty_block(6), None),
    ];

    for (source, condition, body, otherwise) in cases {
        assert_eq!(
            parse(LoopExpr::parser(statement(), expr()), source),
            Ok(LoopExpr { condition, body, otherwise, ty: None }),
            "{source}"
        );
    }
}

#[test]
fn test_loop_expr_errors() {
    let cases = [
        ("{}", at(Token::LeftCurly, 1, 1), label("while loop")),
        ("{}", at(Token::LeftCurly, 1, 1), label("infinite loop")),
        ("while {}", at(Token::LeftCurly, 7, 7), label("variable")),
        ("while a;", at(Token::Semicolon, 8, 8), label("block")),
        (
            "while a {};",
            at(Token::Semicolon, 11, 11),
            token(Token::Else),
        ),
        (
            "while a {} else;",
            at(Token::Semicolon, 16, 16),
            label("block"),
        ),
        ("loop;", at(Token::Semicolon, 5, 5), label("block")),
    ];

    for (source, found, expected) in cases {
        assert_error(
            LoopExpr::parser(statement(), expr()),
            source,
            found,
            expected,
        );
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
