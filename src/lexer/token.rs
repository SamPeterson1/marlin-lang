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

use std::cmp;
use std::fmt;
use std::fmt::Display;

use logos::Lexer;
use logos::Logos;
use ordered_float::NotNan;
use serde::Serialize;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    line: usize,
    char: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositionRange {
    start: Position,
    end: Position,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub enum TokenError {
    #[default]
    Unknown,
}

#[derive(Logos, Debug, Clone, PartialEq, Eq)]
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

    #[token("::")]
    DoubleColon,

    #[token(".")]
    Dot,

    #[token(",")]
    Comma,

    #[token("=")]
    Assignment,

    #[token("$")]
    DollarSign,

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

    #[token("from")]
    From,

    #[token("require")]
    Require,

    #[token("scope")]
    Scope,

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

    #[token("as")]
    As,

    #[token("extern")]
    Extern,

    #[token("new")]
    New,

    #[token("let")]
    Let,

    #[token("delete")]
    Delete,

    #[token("if")]
    If,

    #[token("else")]
    Else,

    #[token("for")]
    For,

    #[token("fn")]
    Fn,

    #[token("while")]
    While,

    #[token("loop")]
    Loop,

    #[token("break")]
    Break,

    #[token("alloc")]
    Alloc,

    /// `result`, `result!`, `result!!`, ...: the number of `!` is how many blocks further out to exit.
    #[regex("result!*", |lex| lex.slice().len() - "result".len())]
    Result(usize),

    #[token("return")]
    Return,

    #[token("impl")]
    Impl,

    #[token("int")]
    Int,

    #[token("double")]
    Double,

    #[token("bool")]
    Bool,

    #[token("char")]
    Char,

    #[token("struct")]
    Struct,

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

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.char)
    }
}

impl Serialize for Position {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("{}", self))
    }
}

impl Position {
    pub fn new(line: usize, char: usize) -> Position {
        Position { line, char }
    }
}

impl fmt::Display for PositionRange {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}-{}", self.start, self.end)
    }
}

impl Serialize for PositionRange {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("[{} - {}]", self.start, self.end))
    }
}

impl PositionRange {
    #[allow(dead_code)]
    pub fn zero() -> PositionRange {
        PositionRange {
            start: Position { line: 0, char: 0 },
            end: Position { line: 0, char: 0 },
        }
    }

    pub fn concat(a: &PositionRange, b: &PositionRange) -> PositionRange {
        let start = Position {
            line: cmp::min(a.start.line, b.start.line),
            char: cmp::min(a.start.char, b.start.char),
        };

        let end = Position {
            line: cmp::max(a.end.line, b.end.line),
            char: cmp::max(a.end.char, b.end.char),
        };

        PositionRange { start, end }
    }

    pub fn new(start: Position, end: Position) -> Self {
        Self { start, end }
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
            Token::DoubleColon => write!(f, "::"),
            Token::Dot => write!(f, "."),
            Token::Comma => write!(f, ","),
            Token::Assignment => write!(f, "="),
            Token::DollarSign => write!(f, "$"),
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

fn inner_iter(lex: &mut Lexer<Token>) -> (impl Iterator<Item = char>, usize) {
    let slice = lex.slice();
    let inner = &slice[1..slice.len() - 1];

    (inner.chars(), slice.len())
}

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
