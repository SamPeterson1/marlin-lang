// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the function definition parser.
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

use super::FnItem;
use crate::ast::ParsedTypeEnum;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::empty_block;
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
fn test_fn_item() {
    assert_eq!(
        parse(FnItem::parser(), "fn f() -> int {}"),
        Ok(FnItem {
            name: at("f".to_string(), 4, 4),
            args: vec![],
            ret_ty: ty(ParsedTypeEnum::Integer, 11, 13),
            body: empty_block(15),
        })
    );
    assert_eq!(
        parse(FnItem::parser(), "fn f(a: int, b: char) -> void {}"),
        Ok(FnItem {
            name: at("f".to_string(), 4, 4),
            args: vec![
                (
                    at("a".to_string(), 6, 6),
                    None,
                    ty(ParsedTypeEnum::Integer, 9, 11)
                ),
                (
                    at("b".to_string(), 14, 14),
                    None,
                    ty(ParsedTypeEnum::Char, 17, 20)
                ),
            ],
            ret_ty: ty(ParsedTypeEnum::Void, 26, 29),
            body: empty_block(31),
        })
    );
}

#[test]
fn test_fn_item_errors() {
    let cases = [
        (
            "f()",
            at(Token::Identifier("f".to_string()), 1, 1),
            token(Token::Fn),
        ),
        ("fn ()", at(Token::LeftParen, 4, 4), label("identifier")),
        ("fn f ->", at(Token::Arrow, 6, 7), token(Token::LeftParen)),
        ("fn f(int)", at(Token::Int, 6, 8), label("identifier")),
        ("fn f(a int)", at(Token::Int, 8, 10), token(Token::Colon)),
        ("fn f(a:)", at(Token::RightParen, 8, 8), label("type")),
        (
            "fn f(a: int ->",
            at(Token::Arrow, 13, 14),
            token(Token::Comma),
        ),
        (
            "fn f(a: int ->",
            at(Token::Arrow, 13, 14),
            token(Token::RightParen),
        ),
        ("fn f() int", at(Token::Int, 8, 10), token(Token::Arrow)),
        ("fn f() -> {}", at(Token::LeftCurly, 11, 11), label("type")),
        (
            "fn f() -> int;",
            at(Token::Semicolon, 14, 14),
            label("block"),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(FnItem::parser(), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
