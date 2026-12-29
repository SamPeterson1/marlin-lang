// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the semantic tokens.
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

use crate::semantic_tokens::highlight;
use crate::semantic_tokens::legend;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Highlights a source string, and shows each token's type after it.
///
/// # Arguments
/// - `source`: the source, which must be ASCII so that columns are bytes.
///
/// # Returns
/// Each highlighted token, as `text@type`.
fn labelled(source: &str) -> Vec<String> {
    let legend = legend();
    let lines: Vec<&str> = source.split('\n').collect();
    let (mut line, mut column) = (0, 0);
    highlight(source)
        .iter()
        .map(|token| {
            if token.delta_line > 0 {
                column = 0;
            }
            line += token.delta_line as usize;
            column += token.delta_start as usize;
            let text = &lines[line][column..column + token.length as usize];
            format!("{text}@{}", legend[token.token_type as usize].as_str())
        })
        .collect()
}

#[test]
fn test_highlight() {
    let source = r#"
fn add(a: i32, b: *[]u8) -> bool {
    let f64 x = 1.5f64;

    print("hi\n" as *[]u8); result! a + 'c' == true;
}"#;
    let expected = "fn@keyword add@function a@parameter i32@type b@parameter *@operator u8@type \
        ->@operator bool@type let@keyword f64@type x@variable =@operator 1.5f64@number \
        print@function \"hi\\n\"@string as@keyword *@operator u8@type result!@keyword a@variable \
        +@operator 'c'@number ==@operator true@keyword";

    assert_eq!(labelled(source).join(" "), expected);
}

#[test]
fn test_highlight_incomplete() {
    assert_eq!(labelled(""), Vec::<String>::new());
    assert_eq!(labelled("fn main("), ["fn@keyword", "main@function"]);
}

#[test]
fn test_highlight_utf16() {
    // 🦀 is 2 UTF-16 code units
    let tokens = highlight("\"🦀\" x");
    assert_eq!((tokens[0].delta_start, tokens[0].length), (0, 4));
    assert_eq!((tokens[1].delta_start, tokens[1].length), (5, 1));
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
