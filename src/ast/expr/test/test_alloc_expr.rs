// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the `alloc` expression parser. The types it can allocate are left to the tests for `ParsedType`.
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

use super::AllocExpr;
use crate::ast::ParsedTypeEnum;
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
fn test_alloc_expr() {
    assert_eq!(
        parse(AllocExpr::parser(), "alloc int[42]"),
        Ok(AllocExpr {
            alloc_ty: ty(ParsedTypeEnum::Integer, 7, 9),
            size: at(42, 11, 12),
            ty: None,
        })
    );
}

#[test]
fn test_alloc_expr_errors() {
    let cases = [
        ("int[3]", at(Token::Int, 1, 3), label("alloc")),
        ("alloc [3]", at(Token::LeftSquare, 7, 7), label("type")),
        (
            "alloc int 3]",
            at(Token::IntLiteral(3), 11, 11),
            token(Token::LeftSquare),
        ),
        (
            "alloc int[]",
            at(Token::RightSquare, 11, 11),
            label("integer literal"),
        ),
        (
            "alloc int[3)",
            at(Token::RightParen, 12, 12),
            token(Token::RightSquare),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(AllocExpr::parser(), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
