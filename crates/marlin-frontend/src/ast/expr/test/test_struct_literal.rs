// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the struct literal parser.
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

use super::StructLiteral;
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
fn test_struct_literal() {
    let cases = [
        ("S.{}", vec![]),
        (
            "S.{ a: x, b: y }",
            vec![
                (at("a".to_string(), 5, 5), boxed_var("x", 8)),
                (at("b".to_string(), 11, 11), boxed_var("y", 14)),
            ],
        ),
    ];

    for (source, fields) in cases {
        assert_eq!(
            parse(StructLiteral::parser(expr()), source),
            Ok(StructLiteral { ty: at("S".to_string(), 1, 1), fields }),
            "{source}"
        );
    }
}

#[test]
fn test_struct_literal_errors() {
    let identifier = |name: &str, column| at(Token::Identifier(name.to_string()), column, column);
    let cases = [
        // without the `.`, the `S` in `while S {}` would be ambiguous
        ("S {}", at(Token::LeftCurly, 3, 3), token(Token::Dot)),
        ("S.a", identifier("a", 3), token(Token::LeftCurly)),
        (
            "S.{ ;",
            at(Token::Semicolon, 5, 5),
            token(Token::RightCurly),
        ),
        ("S.{ a x", identifier("x", 7), token(Token::Colon)),
        ("S.{ a: }", at(Token::RightCurly, 8, 8), label("variable")),
        ("S.{ a: x y", identifier("y", 10), token(Token::Comma)),
        ("S.{ a: x y", identifier("y", 10), token(Token::RightCurly)),
    ];

    for (source, found, expected) in cases {
        assert_error(StructLiteral::parser(expr()), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
