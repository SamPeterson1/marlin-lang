// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the program parser.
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

use super::BasicType;
use super::FnItem;
use super::Program;
use super::ProgramItem;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::empty_block;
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
fn test_program() {
    let item = |name: &str, start: usize| {
        let item = FnItem {
            name: at(name.to_string(), start + 3, start + 3),
            args: vec![],
            ret_ty: ty(BasicType::I64, start + 10, start + 12),
            body: empty_block(start + 14),
        };
        at(
            ProgramItem::Fn(at(item, start, start + 15)),
            start,
            start + 15,
        )
    };

    assert_eq!(parse(Program::parser(), ""), Ok(Program { items: vec![] }));
    assert_eq!(
        parse(Program::parser(), "fn f() -> i64 {} fn g() -> i64 {}"),
        Ok(Program { items: vec![item("f", 1), item("g", 18)] })
    );
}

#[test]
fn test_program_errors() {
    assert_error(
        Program::parser(),
        ";",
        at(Token::Semicolon, 1, 1),
        token(Token::Fn),
    );
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
