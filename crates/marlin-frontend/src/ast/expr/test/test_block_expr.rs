// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the block expression parser.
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

use super::BlockExpr;
use crate::ast::Statement;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::statement;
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
fn test_block_expr() {
    let cases = [
        ("{}", vec![]),
        (
            "{;;}",
            vec![at(Statement::Empty, 2, 2), at(Statement::Empty, 3, 3)],
        ),
    ];

    for (source, statements) in cases {
        assert_eq!(
            parse(BlockExpr::parser(statement()), source),
            Ok(BlockExpr { statements, ty: None }),
            "{source}"
        );
    }
}

#[test]
fn test_block_expr_errors() {
    let cases = [
        (";}", at(Token::Semicolon, 1, 1), label("block")),
        ("{;)", at(Token::RightParen, 3, 3), token(Token::RightCurly)),
    ];

    for (source, found, expected) in cases {
        assert_error(BlockExpr::parser(statement()), source, found, expected);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
