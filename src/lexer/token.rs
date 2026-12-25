// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Token definitions and source positions.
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

#[cfg(test)]
use chumsky::span::SimpleSpan;
use logos::Lexer;
use logos::Logos;
use ordered_float::NotNan;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    line: usize,
    char: usize,
}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum TokenError {
    #[default]
    Unknown,
}

#[derive(Logos, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(TokenKind), derive(VariantArray)))]
#[logos(error = TokenError, skip r"[ \t\n\r]+")]
pub enum Token {
    #[token(";")]
    Semicolon,

    #[token("void")]
    Void,

    #[token("%")]
    Percentage,

    #[token("^")]
    Carat,

    #[token(":")]
    Colon,

    #[token(",")]
    Comma,

    #[token("=")]
    Assignment,

    #[token("->")]
    Arrow,

    #[token("{")]
    LeftCurly,

    #[token("}")]
    RightCurly,

    #[token("[")]
    LeftSquare,

    #[token("]")]
    RightSquare,

    #[token("(")]
    LeftParen,

    #[token(")")]
    RightParen,

    #[token("+")]
    Plus,

    #[token("-")]
    Minus,

    #[token("/")]
    Slash,

    #[token("*")]
    Star,

    #[token("&")]
    Ampersand,

    #[token("!=")]
    NotEqual,

    #[token("==")]
    Equal,

    #[token(">")]
    Greater,

    #[token(">=")]
    GreaterEqual,

    #[token("<")]
    Less,

    #[token("<=")]
    LessEqual,

    #[token("and")]
    And,

    #[token("or")]
    Or,

    #[token("!")]
    Not,

    #[token("~")]
    Tilda,

    #[token("|")]
    Bar,

    #[token("<<")]
    LeftShift,

    #[token(">>")]
    RightShift,

    #[token("let")]
    Let,

    #[token("if")]
    If,

    #[token("else")]
    Else,

    #[token("fn")]
    Fn,

    #[token("while")]
    While,

    #[token("loop")]
    Loop,

    #[token("alloc")]
    Alloc,

    /// `result`, `result!`, `result!!`, ...: the number of `!` is how many blocks further out to exit.
    #[regex("result!*", |lex| lex.slice().len() - "result".len())]
    Result(usize),

    #[token("int")]
    Int,

    #[token("double")]
    Double,

    #[token("bool")]
    Bool,

    #[token("char")]
    Char,

    #[regex("[0-9]+", |lex| lex.slice().parse().map_err(|_| TokenError::Unknown))]
    IntLiteral(u64),

    #[regex(r"[0-9]+\.[0-9]+", |lex| lex.slice().parse().map_err(|_| TokenError::Unknown))]
    DoubleLiteral(NotNan<f64>),

    #[regex("true|false", |lex| lex.slice().parse().map_err(|_| TokenError::Unknown))]
    BoolLiteral(bool),

    #[regex(r"'(\\.|[^'\\])'", |lex| parse_char(&mut inner_iter(lex).0).map(|c| c.unwrap()))]
    CharLiteral(char),

    #[regex(r#""(\\.|[^"\\])*""#, parse_string)]
    StringLiteral(String),

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// A zero span to be used in tests that don't care about token spans.
#[cfg(test)]
pub const ZERO_SPAN: SimpleSpan<Position> = SimpleSpan {
    start: Position { line: 0, char: 0 },
    end: Position { line: 0, char: 0 },
    context: (),
};

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.char)
    }
}

impl Position {
    /// Makes a position.
    ///
    /// # Arguments
    /// - `line`: the line number, starting from 1.
    /// - `char`: the column number, starting from 1.
    pub fn new(line: usize, char: usize) -> Position {
        Position { line, char }
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::Semicolon => write!(f, ";"),
            Token::Void => write!(f, "void"),
            Token::Percentage => write!(f, "%"),
            Token::Carat => write!(f, "^"),
            Token::Colon => write!(f, ":"),
            Token::Comma => write!(f, ","),
            Token::Assignment => write!(f, "="),
            Token::Arrow => write!(f, "->"),
            Token::LeftCurly => write!(f, "{{"),
            Token::RightCurly => write!(f, "}}"),
            Token::LeftSquare => write!(f, "["),
            Token::RightSquare => write!(f, "]"),
            Token::LeftParen => write!(f, "("),
            Token::RightParen => write!(f, ")"),
            _ => write!(f, "{:?}", self),
        }
    }
}

/// Strips the quotes from a char or string literal.
///
/// # Arguments
/// - `lex`: the lexer, at the literal.
///
/// # Returns
/// The characters between the quotes, and the length of the whole literal in bytes.
fn inner_iter(lex: &mut Lexer<Token>) -> (impl Iterator<Item = char>, usize) {
    let slice = lex.slice();
    let inner = &slice[1..slice.len() - 1];

    (inner.chars(), slice.len())
}

/// Reads one character of a char or string literal, which may be an escape.
///
/// # Arguments
/// - `chars`: the rest of the literal, which is advanced past the character.
///
/// # Returns
/// The character, `None` at the end of the literal, or `Err` if the escape isn't a known one.
fn parse_char(chars: &mut impl Iterator<Item = char>) -> Result<Option<char>, TokenError> {
    Ok(match chars.next() {
        Some(first) if first == '\\' => {
            let second = chars
                .next()
                .ok_or(TokenError::Unknown)?;
            Some(match second {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '0' => '\0',
                '\\' => '\\',
                '"' => '"',
                '\'' => '\'',
                _ => Err(TokenError::Unknown)?,
            })
        }
        Some(first) => Some(first),
        _ => None,
    })
}

/// Reads the value of a string literal.
///
/// # Arguments
/// - `lex`: the lexer, at the literal.
///
/// # Returns
/// The string without its quotes and with its escapes replaced, or `Err` if an escape isn't a known one.
fn parse_string(lex: &mut Lexer<Token>) -> Result<String, TokenError> {
    let (mut chars, len) = inner_iter(lex);
    let mut result = String::with_capacity(len);

    while let Some(c) = parse_char(&mut chars)? {
        result.push(c);
    }

    Ok(result)
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_token.rs"]
mod test;
