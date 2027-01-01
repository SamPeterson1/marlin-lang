// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the struct definition parser.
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

use super::StructItem;
use crate::ast::BasicType;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::token;
use crate::ast::test_utils::ty;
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
fn test_struct_item() {
    assert_eq!(
        parse(StructItem::parser(), "struct S {}"),
        Ok(StructItem { name: at("S".to_string(), 8, 8), fields: vec![] })
    );
    assert_eq!(
        parse(StructItem::parser(), "struct S { a: i64, b: u8 }"),
        Ok(StructItem {
            name: at("S".to_string(), 8, 8),
            fields: vec![
                (at("a".to_string(), 12, 12), ty(BasicType::I64, 15, 17)),
                (at("b".to_string(), 20, 20), ty(BasicType::U8, 23, 24)),
            ],
        })
    );
}

#[test]
fn test_struct_item_errors() {
    let identifier = |name: &str, column| at(Token::Identifier(name.to_string()), column, column);
    let cases = [
        ("S {}", identifier("S", 1), token(Token::Struct)),
        ("struct {}", at(Token::LeftCurly, 8, 8), label("identifier")),
        ("struct S a", identifier("a", 10), token(Token::LeftCurly)),
        (
            "struct S { i64",
            at(Token::I64, 12, 14),
            label("identifier"),
        ),
        (
            "struct S { i64",
            at(Token::I64, 12, 14),
            token(Token::RightCurly),
        ),
        (
            "struct S { a i64",
            at(Token::I64, 14, 16),
            token(Token::Colon),
        ),
        (
            "struct S { a: }",
            at(Token::RightCurly, 15, 15),
            label("type"),
        ),
        (
            "struct S { a: i64 b",
            identifier("b", 19),
            token(Token::Comma),
        ),
        (
            "struct S { a: i64 b",
            identifier("b", 19),
            token(Token::RightCurly),
        ),
        // no trailing comma
        (
            "struct S { a: i64, }",
            at(Token::RightCurly, 20, 20),
            label("identifier"),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(StructItem::parser(), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
