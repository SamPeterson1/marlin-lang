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

use crate::diagnostic::Diagnostic;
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

/// Turns source text into tokens.
///
/// # Arguments
/// - `source`: the whole source.
///
/// # Returns
/// Each token, with the positions of its first character and of the end of its last. Invalid tokens are
/// left out, and there is a diagnostic for each one.
pub fn lex(source: &str) -> (Vec<(Token, SimpleSpan<Position>)>, Vec<Diagnostic>) {
    let source_map = SourceMap::new(source);
    let mut tokens = vec![];
    let mut diagnostics = vec![];

    for (token, span) in Token::lexer(source).spanned() {
        let span = SimpleSpan {
            start: source_map.position(span.start),
            end: source_map.position(span.end),
            context: (),
        };
        match token {
            Ok(token) => tokens.push((token, span)),
            Err(error) => diagnostics.push(Diagnostic { message: error.to_string(), span }),
        }
    }
    (tokens, diagnostics)
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_lex.rs"]
mod test;
