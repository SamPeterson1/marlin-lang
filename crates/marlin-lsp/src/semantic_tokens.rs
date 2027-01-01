// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Turns source text into LSP semantic tokens, for highlighting.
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

use std::collections::BTreeSet;

use lsp_types::SemanticToken;
use lsp_types::SemanticTokenType;
use marlin_frontend::lexer;
use marlin_frontend::lexer::Position;
use marlin_frontend::lexer::Token;
use strum::VariantArray;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// How a token is highlighted. As a number, it is an index into `legend`.
#[derive(Clone, Copy, VariantArray)]
enum Highlight {
    Keyword,
    Type,
    Number,
    String,
    Function,
    Parameter,
    Variable,
    Operator,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl From<Highlight> for SemanticTokenType {
    /// Converts a highlight to its LSP name.
    ///
    /// # Arguments
    /// - `value`: the highlight.
    fn from(value: Highlight) -> Self {
        match value {
            Highlight::Keyword => Self::KEYWORD,
            Highlight::Type => Self::TYPE,
            Highlight::Number => Self::NUMBER,
            Highlight::String => Self::STRING,
            Highlight::Function => Self::FUNCTION,
            Highlight::Parameter => Self::PARAMETER,
            Highlight::Variable => Self::VARIABLE,
            Highlight::Operator => Self::OPERATOR,
        }
    }
}

/// Lists the LSP name of every highlight, for the editor. A semantic token's type is an index into it.
///
/// # Returns
/// The names, in the order of the variants of `Highlight`.
pub fn legend() -> Vec<SemanticTokenType> {
    Highlight::VARIANTS
        .iter()
        .map(|highlight| (*highlight).into())
        .collect()
}

/// Highlights a source file.
///
/// # Arguments
/// - `source`: the whole source.
/// - `arg_uses`: where each use of a function's argument starts.
/// - `struct_names`: where each name of a struct starts.
///
/// # Returns
/// The highlighted tokens in order, each positioned relative to the one before it. Invalid tokens are
/// not highlighted.
///
/// # Examples
/// ```ignore
/// // a keyword, a type and a variable
/// highlight("let i32 x;", &BTreeSet::new(), &BTreeSet::new());
/// ```
pub fn highlight(
    source: &str,
    arg_uses: &BTreeSet<Position>,
    struct_names: &BTreeSet<Position>,
) -> Vec<SemanticToken> {
    let (tokens, _) = lexer::lex(source);
    let mut result = vec![];
    let mut previous = Position { line: 0, char: 0 };

    for (i, (token, span)) in tokens.iter().enumerate() {
        let next = tokens
            .get(i + 1)
            .map(|(token, _)| token);
        let start = span.start;
        let highlight = if arg_uses.contains(&start) {
            Highlight::Parameter
        } else if struct_names.contains(&start) {
            Highlight::Type
        } else if let Some(highlight) = highlight_of(token, next) {
            highlight
        } else {
            continue;
        };
        let delta_line = start.line - previous.line;
        let delta_start = if delta_line == 0 {
            start.char - previous.char
        } else {
            start.char
        };
        result.push(SemanticToken {
            delta_line: delta_line as u32,
            delta_start: delta_start as u32,
            // no token spans lines
            length: (span.end.char - start.char) as u32,
            token_type: highlight as u32,
            token_modifiers_bitset: 0,
        });
        previous = start;
    }
    result
}

/// Finds how to highlight a token that is not a use of an argument or the name of a struct.
///
/// # Arguments
/// - `token`: the token.
/// - `next`: the token after it, if any. It tells apart the kinds of identifier.
///
/// # Returns
/// The token's highlight, or `None` for punctuation, which isn't highlighted.
fn highlight_of(token: &Token, next: Option<&Token>) -> Option<Highlight> {
    Some(match token {
        Token::And
        | Token::Or
        | Token::Let
        | Token::If
        | Token::Else
        | Token::Fn
        | Token::While
        | Token::Loop
        | Token::As
        | Token::Result(_)
        | Token::BoolLiteral(_)
        | Token::Struct => Highlight::Keyword,

        Token::Void
        | Token::I8
        | Token::U8
        | Token::I32
        | Token::U32
        | Token::I64
        | Token::U64
        | Token::F32
        | Token::F64
        | Token::Bool => Highlight::Type,

        Token::IntLiteral(_) | Token::FloatLiteral(_) => Highlight::Number,

        Token::StringLiteral(_) => Highlight::String,

        Token::Identifier(_) => match next {
            // functions are only ever defined or called by name
            Some(Token::LeftParen) => Highlight::Function,
            // only a parameter's declaration has a colon
            Some(Token::Colon) => Highlight::Parameter,
            _ => Highlight::Variable,
        },

        Token::Percentage
        | Token::Carat
        | Token::Assignment
        | Token::Arrow
        | Token::Plus
        | Token::Minus
        | Token::Slash
        | Token::Star
        | Token::Ampersand
        | Token::NotEqual
        | Token::Equal
        | Token::Greater
        | Token::GreaterEqual
        | Token::Less
        | Token::LessEqual
        | Token::Not
        | Token::Tilda
        | Token::Bar
        | Token::LeftShift
        | Token::RightShift => Highlight::Operator,

        Token::Semicolon
        | Token::Colon
        | Token::Comma
        | Token::LeftCurly
        | Token::RightCurly
        | Token::LeftSquare
        | Token::RightSquare
        | Token::LeftParen
        | Token::RightParen
        | Token::Dot => return None,
    })
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_semantic_tokens.rs"]
mod test;
