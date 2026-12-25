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

use super::ParsedType;
use super::ParsedTypeEnum;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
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
fn test_parsed_type() {
    let cases = [
        ("int", ParsedTypeEnum::Integer),
        ("double", ParsedTypeEnum::Double),
        ("bool", ParsedTypeEnum::Boolean),
        ("char", ParsedTypeEnum::Char),
        ("void", ParsedTypeEnum::Void),
    ];

    for (source, expected) in cases {
        assert_eq!(
            parse(ParsedType::parser(), source),
            Ok(ty(expected, 1, source.len()).inner),
            "{source}"
        );
    }
}

#[test]
fn test_parsed_type_pointers() {
    assert_eq!(
        parse(ParsedType::parser(), "int**"),
        Ok(ParsedType {
            parsed_type: at(ParsedTypeEnum::Integer, 1, 3),
            pointer_levels: 2,
        })
    );
}

#[test]
fn test_parsed_type_errors() {
    assert_error(
        ParsedType::parser(),
        "*int",
        at(Token::Star, 1, 1),
        label("type"),
    );
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
