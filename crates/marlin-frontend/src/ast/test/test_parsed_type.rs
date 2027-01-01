// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the type parser.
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

use super::ArrayType;
use super::BasicType;
use super::ParsedType;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::token;
use crate::ast::test_utils::ty;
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
fn test_parsed_type() {
    let cases = [
        ("i8", BasicType::I8),
        ("u8", BasicType::U8),
        ("i32", BasicType::I32),
        ("u32", BasicType::U32),
        ("i64", BasicType::I64),
        ("u64", BasicType::U64),
        ("f32", BasicType::F32),
        ("f64", BasicType::F64),
        ("bool", BasicType::Boolean),
        ("void", BasicType::Void),
    ];

    for (source, expected) in cases {
        assert_eq!(
            parse(ParsedType::parser(), source),
            Ok(ty(expected, 1, source.len()).inner),
            "{source}"
        );
    }

    assert_eq!(
        parse(ParsedType::parser(), "S"),
        Ok(ParsedType::Struct(at("S".to_string(), 1, 1)))
    );
}

/// Each prefix applies to the whole type after it.
#[test]
fn test_parsed_type_prefixes() {
    // each of these ends at column `end`, and starts as far before it as it needs to
    let int = |end| at(Box::new(ParsedType::Basic(BasicType::I64)), end - 2, end);
    let int_ptr = |end| at(Box::new(ParsedType::Ptr(int(end))), end - 3, end);
    let int_slice = |end| at(Box::new(ParsedType::Slice(int(end))), end - 4, end);
    let int_array = |end| {
        let array = ArrayType { ty: int(end), size: 3 };
        at(Box::new(ParsedType::Array(array)), end - 5, end)
    };

    let cases = [
        ("*i64", *int_ptr(4).inner),
        ("[3]i64", *int_array(6).inner),
        ("[]i64", *int_slice(5).inner),
        ("**i64", ParsedType::Ptr(int_ptr(5))),
        ("*[3]i64", ParsedType::Ptr(int_array(7))),
        ("*[]i64", ParsedType::Ptr(int_slice(6))),
        (
            "[3]*i64",
            ParsedType::Array(ArrayType { ty: int_ptr(7), size: 3 }),
        ),
        ("[]*i64", ParsedType::Slice(int_ptr(6))),
        (
            "[2][3]i64",
            ParsedType::Array(ArrayType { ty: int_array(9), size: 2 }),
        ),
        (
            "*S",
            ParsedType::Ptr(at(
                Box::new(ParsedType::Struct(at("S".to_string(), 2, 2))),
                2,
                2,
            )),
        ),
    ];

    for (source, expected) in cases {
        assert_eq!(
            parse(ParsedType::parser(), source),
            Ok(expected),
            "{source}"
        );
    }
}

#[test]
fn test_parsed_type_errors() {
    let cases = [
        (";", at(Token::Semicolon, 1, 1), label("type")),
        ("*;", at(Token::Semicolon, 2, 2), label("type")),
        ("[*]i64", at(Token::Star, 2, 2), label("integer literal")),
        // a size has no type
        (
            "[3i64]i64",
            at(Token::IntLiteral((3, Some(IntSuffix::I64))), 2, 5),
            label("integer literal"),
        ),
        ("[*]i64", at(Token::Star, 2, 2), token(Token::RightSquare)),
        (
            "[3)i64",
            at(Token::RightParen, 3, 3),
            token(Token::RightSquare),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(ParsedType::parser(), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
