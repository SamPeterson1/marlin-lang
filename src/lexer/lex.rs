// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Runs the lexer over a source file.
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

use chumsky::span::SimpleSpan;
use logos::Logos;

use crate::lexer::source_map::SourceMap;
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

/// Turns source text into tokens. Invalid tokens are printed and left out.
///
/// # Arguments
/// - `source`: the whole source.
///
/// # Returns
/// Each token, with the positions of its first and last characters.
pub fn lex(source: &str) -> Vec<(Token, SimpleSpan<Position>)> {
    let source_map = SourceMap::new(source);
    Token::lexer(source)
        .spanned()
        .map(|(token, span)| {
            (
                token,
                SimpleSpan {
                    start: source_map.position(span.start),
                    end: source_map.position(span.end - 1),
                    context: (),
                },
            )
        })
        .filter_map(|(maybe_token, position)| match maybe_token {
            Ok(token) => Some((token, position)),
            Err(err) => {
                println!("err: {:?}, position: {position}", err);
                None
            }
        })
        .collect()
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_lex.rs"]
mod test;
