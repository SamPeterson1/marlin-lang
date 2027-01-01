// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the statement parser: that it picks the right kind of statement, and requires the `;`.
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

use chumsky::input::IterInput;
use chumsky::prelude::*;

use super::Statement;
use crate::ast::BasicType;
use crate::ast::DeclarationStatement;
use crate::ast::ResultStatement;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::assert_recovers;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::lex;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::token;
use crate::ast::test_utils::ty;
use crate::ast::test_utils::var;
use crate::lexer::Token;
use crate::lexer::ZERO_SPAN;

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
fn test_statement() {
    let declaration = DeclarationStatement {
        identifier: at("a".to_string(), 9, 9),
        declaration_type: ty(BasicType::I64, 5, 7),
        expr: None,
    };
    let result = ResultStatement { depth: 0, expr: boxed_var("a", 8) };

    let cases = [
        ("let i64 a;", Statement::Declaration(at(declaration, 1, 9))),
        ("result a;", Statement::Result(at(result, 1, 8))),
        ("a;", Statement::Expr(var("a", 1))),
        (";", Statement::Empty),
    ];

    for (source, expected) in cases {
        assert_eq!(parse(Statement::parser(), source), Ok(expected), "{source}");
    }
}

#[test]
fn test_statement_errors() {
    assert_error(
        Statement::parser(),
        "{ a };",
        at(Token::RightCurly, 5, 5),
        token(Token::Semicolon),
    );
}

#[test]
fn test_statement_recovery() {
    // where a value is missing after a `=`, the `=` is an error too: it is left over as its own statement
    let cases = [
        (
            "{ let = 5; a b; };", //
            "      ^      ^    ",
        ),
        (
            "{ { a } b c; };", //
            "      ^ ^ ^    ",
        ),
        (
            "{ a let = 5; };", //
            "    ^   ^      ",
        ),
        (
            "if = { a b; } else { c d; };", //
            "   ^     ^             ^    ",
        ),
        (
            "{ let i64 x = let i64 y = a b; };", //
            "            ^ ^             ^    ",
        ),
        (
            "{ let i64 x = result a b; };", //
            "            ^ ^        ^    ",
        ),
        // the fields of a struct literal aren't mistaken for statements
        (
            "{ let = S.{ a: 1i32, b: 2i32 }; a b; };", //
            "      ^                           ^    ",
        ),
    ];

    for (source, marks) in cases {
        assert_recovers(Statement::parser(), source, marks);
    }
}

#[test]
fn test_error_statement() {
    let cases = [
        ("let = 5;", Statement::Error),
        // only the `;` is missing, so the statement is kept
        ("a", Statement::Expr(var("a", 1))),
    ];

    for (source, expected) in cases {
        let tokens = IterInput::new(lex(source).into_iter(), ZERO_SPAN);
        let output = Statement::parser()
            .parse(tokens)
            .into_output();
        assert_eq!(output, Some(expected), "{source}");
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
