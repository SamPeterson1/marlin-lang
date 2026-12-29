// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the source map.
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

use std::assert_eq;

use crate::lexer::source_map::SourceMap;
use crate::lexer::token::Position;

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
fn test_empty_source() {
    let source = "";
    let map = SourceMap::new(source);

    assert_eq!(map.position(0), Position::new(0, 0))
}

#[test]
fn test_one_line_source() {
    let source = "foobar";
    let map = SourceMap::new(source);

    assert_eq!(map.position(0), Position::new(0, 0));
    assert_eq!(map.position(1), Position::new(0, 1));
    assert_eq!(
        map.position(source.len() - 1),
        Position::new(0, source.len() - 1)
    );
}

#[test]
fn test_multi_line_source() {
    let line1 = "abcd\n".to_string();
    let line1_start = 0;
    let line2 = "1234\n";
    let line2_start = line1_start + line1.len();
    let line3 = "foobar";
    let line3_start = line2_start + line2.len();

    let source = line1 + line2 + line3;
    let map = SourceMap::new(&source);

    assert_eq!(map.position(0), Position::new(0, 0));
    assert_eq!(map.position(line2_start), Position::new(1, 0));
    assert_eq!(
        map.position(line2_start + line2.len() - 1),
        Position::new(1, line2.len() - 1)
    );
    assert_eq!(map.position(line2_start + 2), Position::new(1, 2));

    assert_eq!(map.position(line3_start), Position::new(2, 0));
    assert_eq!(
        map.position(line3_start + line3.len() - 1),
        Position::new(2, line3.len() - 1)
    );
    assert_eq!(map.position(line3_start + 4), Position::new(2, 4));
}

#[test]
fn test_newline_only() {
    let source = "\n";
    let map = SourceMap::new(source);

    assert_eq!(map.position(0), Position::new(0, 0));
}

#[test]
fn test_trailing_newline() {
    let source = "foobar\n";
    let map = SourceMap::new(source);

    assert_eq!(map.position(0), Position::new(0, 0));
    assert_eq!(map.position(3), Position::new(0, 3));
    assert_eq!(
        map.position(source.len() - 1),
        Position::new(0, source.len() - 1)
    );
}

#[test]
fn test_non_ascii_source() {
    // é is 2 bytes and 🦀 is 4, but they are 1 and 2 UTF-16 code units
    let source = "é🦀a\nb";
    let map = SourceMap::new(source);

    assert_eq!(map.position(0), Position::new(0, 0));
    assert_eq!(map.position(2), Position::new(0, 1));
    // the last byte of a character is still in its column
    assert_eq!(map.position(5), Position::new(0, 1));
    assert_eq!(map.position(6), Position::new(0, 3));
    assert_eq!(map.position(8), Position::new(1, 0));
    // the end of the source is a position too
    assert_eq!(map.position(9), Position::new(1, 1));
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
