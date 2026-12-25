// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the declaration statement parser.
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

use super::DeclarationStatement;
use crate::ast::ParsedTypeEnum;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::expr;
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
fn test_declaration_statement() {
    let cases = [
        ("let int a", None),
        ("let int a = b", Some(boxed_var("b", 13))),
    ];

    for (source, expr_node) in cases {
        assert_eq!(
            parse(DeclarationStatement::parser(expr()), source),
            Ok(DeclarationStatement {
                identifier: at("a".to_string(), 9, 9),
                declaration_type: ty(ParsedTypeEnum::Integer, 5, 7),
                expr: expr_node,
                id: None,
            }),
            "{source}"
        );
    }
}

#[test]
fn test_declaration_statement_errors() {
    let cases = [
        ("int a", at(Token::Int, 1, 3), token(Token::Let)),
        ("let = b", at(Token::Assignment, 5, 5), label("type")),
        (
            "let int = b",
            at(Token::Assignment, 9, 9),
            label("identifier"),
        ),
        (
            "let int a ;",
            at(Token::Semicolon, 11, 11),
            token(Token::Assignment),
        ),
        (
            "let int a = ;",
            at(Token::Semicolon, 13, 13),
            label("variable"),
        ),
    ];

    for (source, found, expected) in cases {
        assert_error(
            DeclarationStatement::parser(expr()),
            source,
            found,
            expected,
        );
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
