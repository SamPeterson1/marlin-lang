// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for `lex`.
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

use chumsky::span::SimpleSpan;

use crate::lexer::lex;
use crate::lexer::token::Position;
use crate::lexer::token::Token;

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
fn test_lex_empty() {
    assert_eq!(lex::lex(""), vec![]);
    assert_eq!(lex::lex(" \n\t"), vec![]);
}

#[test]
#[should_panic(expected = "err: Unknown, position: 1:3..1:4")]
fn test_lex_invalid() {
    lex::lex("a ? b");
}

#[test]
fn test_lex() {
    let line1 = "before after\n".to_string();
    let line2 = "newline";
    let source = line1.clone() + line2;

    let tokens = lex::lex(&source);

    assert_eq!(
        tokens,
        vec![
            (
                Token::Identifier("before".to_string()),
                SimpleSpan {
                    start: Position { line: 0, char: 0 },
                    end: Position { line: 0, char: 6 },
                    context: (),
                }
            ),
            (
                Token::Identifier("after".to_string()),
                SimpleSpan {
                    start: Position { line: 0, char: 7 },
                    end: Position { line: 0, char: line1.len() - 1 },
                    context: (),
                }
            ),
            (
                Token::Identifier("newline".to_string()),
                SimpleSpan {
                    start: Position { line: 1, char: 0 },
                    end: Position { line: 1, char: 7 },
                    context: (),
                }
            )
        ]
    );
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
