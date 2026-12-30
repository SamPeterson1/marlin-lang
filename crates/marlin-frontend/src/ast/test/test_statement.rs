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

use super::Statement;
use crate::ast::BasicType;
use crate::ast::DeclarationStatement;
use crate::ast::ResultStatement;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::token;
use crate::ast::test_utils::ty;
use crate::ast::test_utils::var;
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
        "a }",
        at(Token::RightCurly, 3, 3),
        token(Token::Semicolon),
    );
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
