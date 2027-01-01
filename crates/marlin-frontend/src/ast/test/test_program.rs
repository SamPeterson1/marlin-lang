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
use super::StructItem;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::assert_recovers;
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

    let struct_item = StructItem { name: at("S".to_string(), 8, 8), fields: vec![] };
    let struct_item = at(ProgramItem::Struct(at(struct_item, 1, 11)), 1, 11);
    assert_eq!(
        parse(Program::parser(), "struct S {} fn f() -> i64 {}"),
        Ok(Program { items: vec![struct_item, item("f", 13)] })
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

#[test]
fn test_program_diagnostics() {
    let source = "fn f() -> i64 {
    let = 5;
    let i64 x = ???;
}
fn g() -> i64 {";

    let (_, diagnostics) = Program::parse(source);
    let mut positions: Vec<_> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic.span.start.to_string())
        .collect();
    positions.sort();
    // every `?` is invalid, so there is no value after the `=`, and nothing closes `g`
    assert_eq!(
        positions,
        ["2:9", "3:15", "3:17", "3:18", "3:19", "3:20", "5:16"]
    );
}

#[test]
fn test_program_recovery() {
    let program = assert_recovers(
        Program::parser(),
        "fn f( -> i64 {} fn g() -> i64 { a b; }", //
        "      ^                           ^   ",
    );
    assert_eq!(program.items.len(), 2);
    assert_eq!(program.items[0].inner, ProgramItem::Error);
    assert!(matches!(program.items[1].inner, ProgramItem::Fn(_)));

    // a struct is also a place to restart
    let program = assert_recovers(
        Program::parser(),
        "fn f( -> i64 {} struct S {} struct { a: i64 } fn g() -> i64 {}", //
        "      ^                            ^                          ",
    );
    assert_eq!(program.items.len(), 4);
    assert_eq!(program.items[0].inner, ProgramItem::Error);
    assert!(matches!(program.items[1].inner, ProgramItem::Struct(_)));
    assert_eq!(program.items[2].inner, ProgramItem::Error);
    assert!(matches!(program.items[3].inner, ProgramItem::Fn(_)));
}

#[test]
fn test_unclosed_block() {
    // the errors before and after the missing `}` are still found
    let program = assert_recovers(
        Program::parser(),
        "fn f() -> i64 { a b; fn g() -> i64 { c d; }", //
        "                  ^  ^                 ^   ",
    );
    assert_eq!(program.items.len(), 2);
    for item in program.items {
        assert!(matches!(item.inner, ProgramItem::Fn(_)));
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
