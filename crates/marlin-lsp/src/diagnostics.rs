// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Converts the errors in a source file for the editor.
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
use marlin_frontend::diagnostic;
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

/// Converts an error to an LSP diagnostic.
///
/// # Arguments
/// - `diagnostic`: the error.
///
/// # Examples
/// ```ignore
/// let (_, diagnostics) = Program::parse("fn main() -> void { let = 5; }");
/// diagnostics.into_iter().map(to_lsp); // an error at the `=`
/// ```
pub fn to_lsp(diagnostic: diagnostic::Diagnostic) -> Diagnostic {
    Diagnostic {
        range: Range {
            start: position(diagnostic.span.start),
            end: position(diagnostic.span.end),
        },
        severity: Some(DiagnosticSeverity::ERROR),
        source: Some("marlin".to_string()),
        message: diagnostic.message,
        ..Default::default()
    }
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
