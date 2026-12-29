// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Converts offsets in the source to line and column positions.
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

use crate::lexer::token::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub struct SourceMap<'src> {
    source: &'src str,
    /// The byte offset that each line starts at.
    line_starts: Vec<usize>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl<'src> SourceMap<'src> {
    /// Finds where each line of a source file starts.
    ///
    /// # Arguments
    /// - `source`: the whole source.
    pub fn new(source: &'src str) -> Self {
        Self {
            source,
            line_starts: std::iter::once(0)
                .chain(
                    source
                        .match_indices('\n')
                        .map(|(i, _)| i + 1),
                )
                .collect(),
        }
    }

    /// Converts a byte offset in the source to a position.
    ///
    /// # Arguments
    /// - `index`: the byte offset, which is how logos gives the bounds of a token.
    ///
    /// # Returns
    /// The position of the byte offset in the source.
    pub fn position(&self, index: usize) -> Position {
        let line_idx = self
            .line_starts
            .partition_point(|&i| index >= i)
            - 1;
        let line_start = self.line_starts[line_idx];
        let char_idx = self.source[line_start..]
            .char_indices()
            .take_while(|(i, char)| line_start + i + char.len_utf8() <= index)
            .map(|(_, char)| char.len_utf16())
            .sum();

        Position { line: line_idx, char: char_idx }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_source_map.rs"]
mod test;
