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

use lsp_types::SemanticToken;
use lsp_types::SemanticTokenType;
use marlin_frontend::lexer;
use marlin_frontend::lexer::Position;
use marlin_frontend::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Every type of token that `highlight` gives. A semantic token's type is an index into this.
pub const LEGEND: [SemanticTokenType; 8] = [
    SemanticTokenType::KEYWORD,
    SemanticTokenType::TYPE,
    SemanticTokenType::NUMBER,
    SemanticTokenType::STRING,
    SemanticTokenType::FUNCTION,
    SemanticTokenType::PARAMETER,
    SemanticTokenType::VARIABLE,
    SemanticTokenType::OPERATOR,
];

/// Highlights a source file.
///
/// # Arguments
/// - `source`: the whole source.
///
/// # Returns
/// The highlighted tokens in order, each positioned relative to the one before it.
///
/// # Panics
/// If the source has an invalid token.
///
/// # Examples
/// ```ignore
/// highlight("let i32 x;"); // a keyword, a type and a variable
/// ```
pub fn highlight(source: &str) -> Vec<SemanticToken> {
    let tokens = lexer::lex(source);
    let mut result = vec![];
    let mut previous = Position { line: 0, char: 0 };

    for (i, (token, span)) in tokens.iter().enumerate() {
        let next = tokens
            .get(i + 1)
            .map(|(token, _)| token);
        let Some(token_type) = token_type(token, next) else {
            continue;
        };
        let start = span.start;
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
            token_type: LEGEND
                .iter()
                .position(|entry| *entry == token_type)
                .expect("every type is in the legend") as u32,
            token_modifiers_bitset: 0,
        });
        previous = start;
    }
    result
}

/// Finds how to highlight a token.
///
/// # Arguments
/// - `token`: the token.
/// - `next`: the token after it, if any. It tells apart the kinds of identifier.
///
/// # Returns
/// The type of the token, or `None` for punctuation, which isn't highlighted.
fn token_type(token: &Token, next: Option<&Token>) -> Option<SemanticTokenType> {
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
        | Token::BoolLiteral(_) => SemanticTokenType::KEYWORD,

        Token::Void
        | Token::I8
        | Token::U8
        | Token::I32
        | Token::U32
        | Token::I64
        | Token::U64
        | Token::F32
        | Token::F64
        | Token::Bool => SemanticTokenType::TYPE,

        Token::IntLiteral(_) | Token::FloatLiteral(_) => SemanticTokenType::NUMBER,

        Token::StringLiteral(_) => SemanticTokenType::STRING,

        Token::Identifier(_) => match next {
            // functions are only ever defined or called by name
            Some(Token::LeftParen) => SemanticTokenType::FUNCTION,
            // only a parameter's declaration has a colon
            Some(Token::Colon) => SemanticTokenType::PARAMETER,
            _ => SemanticTokenType::VARIABLE,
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
        | Token::RightShift => SemanticTokenType::OPERATOR,

        Token::Semicolon
        | Token::Colon
        | Token::Comma
        | Token::LeftCurly
        | Token::RightCurly
        | Token::LeftSquare
        | Token::RightSquare
        | Token::LeftParen
        | Token::RightParen => return None,
    })
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_semantic_tokens.rs"]
mod test;
