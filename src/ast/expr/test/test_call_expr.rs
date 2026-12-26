// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the call expression parser.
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

use super::CallExpr;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::expr;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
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
fn test_call_expr() {
    let cases = [
        ("f()", vec![]),
        ("f(a, b)", vec![boxed_var("a", 3), boxed_var("b", 6)]),
    ];

    for (source, args) in cases {
        assert_eq!(
            parse(CallExpr::parser(expr()), source),
            Ok(CallExpr {
                fn_name: at("f".to_string(), 1, 1),
                fn_ty: None,
                args,
                ty: None
            }),
            "{source}"
        );
    }
}

#[test]
fn test_call_expr_errors() {
    let cases = [
        ("()", at(Token::LeftParen, 1, 1), label("function call")),
        ("f;", at(Token::Semicolon, 2, 2), token(Token::LeftParen)),
        ("f(a;", at(Token::Semicolon, 4, 4), token(Token::Comma)),
        ("f(a;", at(Token::Semicolon, 4, 4), token(Token::RightParen)),
        ("f(a,)", at(Token::RightParen, 5, 5), label("variable")),
    ];

    for (source, found, expected) in cases {
        assert_error(CallExpr::parser(expr()), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
