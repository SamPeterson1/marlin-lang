// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the if expression parser.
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

use super::IfBranch;
use super::IfExpr;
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
fn test_if_expr() {
    // a branch's span starts at its condition, not at its `if`
    let branch = |name, start| {
        let condition = boxed_var(name, start);
        let body = empty_block(start + 2);
        at(IfBranch { condition, body }, start, start + 3)
    };

    let cases = [
        ("if a {}", vec![branch("a", 4)], None),
        (
            "if a {} else {}",
            vec![branch("a", 4)],
            Some(empty_block(14)),
        ),
        (
            "if a {} else if b {} else if c {}",
            vec![branch("a", 4), branch("b", 17), branch("c", 30)],
            None,
        ),
        (
            "if a {} else if b {} else {}",
            vec![branch("a", 4), branch("b", 17)],
            Some(empty_block(27)),
        ),
    ];

    for (source, branches, otherwise) in cases {
        assert_eq!(
            parse(IfExpr::parser(statement(), expr()), source),
            Ok(IfExpr { branches, otherwise, ty: None }),
            "{source}"
        );
    }
}

#[test]
fn test_if_expr_errors() {
    let cases = [
        ("else {}", at(Token::Else, 1, 4), label("if")),
        ("if {}", at(Token::LeftCurly, 4, 4), label("variable")),
        ("if a;", at(Token::Semicolon, 5, 5), label("block")),
        ("if a {};", at(Token::Semicolon, 8, 8), token(Token::Else)),
        (
            "if a {} else;",
            at(Token::Semicolon, 13, 13),
            token(Token::If),
        ),
        (
            "if a {} else;",
            at(Token::Semicolon, 13, 13),
            label("block"),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(IfExpr::parser(statement(), expr()), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
