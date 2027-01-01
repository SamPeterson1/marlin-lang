// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the result statement parser.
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

use super::ResultStatement;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::expr;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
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
fn test_result_statement() {
    assert_eq!(
        parse(ResultStatement::parser(expr()), "result!! a"),
        Ok(ResultStatement { depth: 2, expr: boxed_var("a", 10) })
    );
}

#[test]
fn test_result_statement_errors() {
    let cases = [
        (";", at(Token::Semicolon, 1, 1), label("result")),
        ("result ;", at(Token::Semicolon, 8, 8), label("variable")),
    ];

    for (source, found, expected) in cases {
        assert_error(ResultStatement::parser(expr()), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
