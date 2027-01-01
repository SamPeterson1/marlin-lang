// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the literal expression parser. How each literal is written is left to the lexer's tests.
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

use ordered_float::NotNan;

use crate::ast::Literal;
use crate::ast::LiteralExpr;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::expr;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;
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
fn test_literal_expr() {
    let cases = [
        ("42u8", Literal::Int(42, IntSuffix::U8)),
        ("42", Literal::Int(42, IntSuffix::I32)),
        (
            "1.5f32",
            Literal::Float(NotNan::new(1.5).unwrap(), FloatSuffix::F32),
        ),
        ("true", Literal::Bool(true)),
        ("'a'", Literal::Int(97, IntSuffix::U8)),
        ("\"hi\"", Literal::String("hi".to_string())),
    ];

    for (source, literal) in cases {
        assert_eq!(
            parse(LiteralExpr::parser(expr()), source),
            Ok(LiteralExpr { value: at(literal, 1, source.len()) }),
            "{source}"
        );
    }

    let literal = parse(LiteralExpr::parser(expr()), "S.{}").unwrap();
    assert!(matches!(literal.value.inner, Literal::Struct(_)));
}

#[test]
fn test_literal_expr_errors() {
    assert_error(
        LiteralExpr::parser(expr()),
        ";",
        at(Token::Semicolon, 1, 1),
        label("literal"),
    );
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
