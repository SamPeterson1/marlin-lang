// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Errors in the source, in the form that they are shown to the user.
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

use std::fmt;
use std::fmt::Display;

use chumsky::error::Rich;
use chumsky::error::RichPattern;
use chumsky::span::SimpleSpan;

use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// An error in the source, from any stage of the front end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    /// The part of the source that the error is at.
    pub span: SimpleSpan<Position>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl From<Rich<'_, Token, SimpleSpan<Position>>> for Diagnostic {
    /// Converts a parser error to a diagnostic.
    ///
    /// # Arguments
    /// - `value`: the error.
    fn from(value: Rich<'_, Token, SimpleSpan<Position>>) -> Self {
        Self { message: message(&value), span: *value.span() }
    }
}

/// Writes the message for a parser error, such as "expected operator or `;`, found `b`".
///
/// # Arguments
/// - `error`: the error.
fn message(error: &Rich<'_, Token, SimpleSpan<Position>>) -> String {
    let found = error
        .found()
        .map_or("end of file".to_string(), |token| format!("`{token}`"));
    let expected: Vec<_> = error
        .expected()
        .filter_map(|pattern| match pattern {
            RichPattern::Token(token) => Some(format!("`{}`", **token)),
            RichPattern::Label(label) => Some(label.to_string()),
            RichPattern::Identifier(name) => Some(format!("`{name}`")),
            RichPattern::EndOfInput => Some("end of file".to_string()),
            // `Any` and `SomethingElse` say nothing about what to write instead
            _ => None,
        })
        .collect();

    match expected.as_slice() {
        [] => format!("unexpected {found}"),
        [only] => format!("expected {only}, found {found}"),
        [first @ .., last] => format!("expected {} or {last}, found {found}", first.join(", ")),
    }
}

impl Display for Diagnostic {
    /// Writes the diagnostic as `line:column: message`.
    ///
    /// # Arguments
    /// - `f`: the formatter to write to.
    ///
    /// # Returns
    /// `Err` if writing fails.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.span.start, self.message)
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_diagnostic.rs"]
mod test;
