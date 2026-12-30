// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Finds the errors to show in a source file.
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

use lsp_types::Diagnostic;
use lsp_types::DiagnosticSeverity;
use lsp_types::Position;
use lsp_types::Range;
use marlin_frontend::ast::Program;
use marlin_frontend::lexer;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Finds the lexer and parser errors in a source file.
///
/// # Arguments
/// - `source`: the whole source.
///
/// # Returns
/// The errors, in no particular order.
///
/// # Examples
/// ```ignore
/// diagnose("fn main() -> i32 { let = 5; }"); // an error at the `=`
/// ```
pub fn diagnose(source: &str) -> Vec<Diagnostic> {
    let (_, diagnostics) = Program::parse(source);
    diagnostics
        .into_iter()
        .map(|diagnostic| Diagnostic {
            range: Range {
                start: position(diagnostic.span.start),
                end: position(diagnostic.span.end),
            },
            severity: Some(DiagnosticSeverity::ERROR),
            source: Some("marlin".to_string()),
            message: diagnostic.message,
            ..Default::default()
        })
        .collect()
}

/// Converts a source position to an LSP one. Both count UTF-16 code units from 0.
///
/// # Arguments
/// - `position`: the position.
fn position(position: lexer::Position) -> Position {
    Position { line: position.line as u32, character: position.char as u32 }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
