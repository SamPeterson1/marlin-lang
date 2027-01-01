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
use std::fmt::write;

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

/// The location of a single UTF-16 code unit in the source code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    /// The line number, starting from 0.
    pub line: usize,
    /// The column in UTF-16 code units, starting from 0.
    pub char: usize,
}

#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub enum TokenError {
    #[default]
    Unknown,
}

/// The type at the end of an integer literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(VariantArray))]
pub enum IntSuffix {
    I8,
    U8,
    I32,
    U32,
    I64,
    U64,
}

/// The type at the end of a float literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(test, derive(VariantArray))]
pub enum FloatSuffix {
    F32,
    F64,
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

    #[token(".")]
    Dot,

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

    #[token("as")]
    As,

    #[token("struct")]
    Struct,

    /// `result`, `result!`, `result!!`, ...: the number of `!` is how many blocks further out to exit.
    #[regex("result!*", |lex| lex.slice().len() - "result".len())]
    Result(usize),

    #[token("i8")]
    I8,

    #[token("u8")]
    U8,

    #[token("i32")]
    I32,

    #[token("u32")]
    U32,

    #[token("i64")]
    I64,

    #[token("u64")]
    U64,

    #[token("f32")]
    F32,

    #[token("f64")]
    F64,

    #[token("bool")]
    Bool,

    /// The value and its type, if it is written: an array's size can't have one, and any other integer without
    /// one is an i32. A char literal is another way to write a u8.
    #[regex("(0x[0-9a-fA-F]+|0b[01]+|[0-9]+)(i8|u8|i32|u32|i64|u64)?", |lex| parse_int(lex.slice()))]
    #[regex(r"'(\\[^\n\r]|[^'\\\n\r])'", parse_char_literal)]
    IntLiteral((u64, Option<IntSuffix>)),

    /// The value and its type, which is f32 if it isn't written.
    #[regex(r"[0-9]+\.[0-9]+(f32|f64)?", |lex| parse_float(lex.slice()))]
    FloatLiteral((NotNan<f64>, FloatSuffix)),

    #[regex("true|false", |lex| lex.slice().parse().map_err(|_| TokenError::Unknown))]
    BoolLiteral(bool),

    #[regex(r#""(\\[^\n\r]|[^"\\\n\r])*""#, parse_string)]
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
    /// Writes the position as `line:column`, both counting from 1 as editors do.
    ///
    /// # Arguments
    /// - `f`: the formatter to write to.
    ///
    /// # Returns
    /// `Err` if writing fails.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}", self.line + 1, self.char + 1)
    }
}

impl Token {
    /// Whether the token can only be the start of a top-level item, so that the parser can restart there
    /// after an error.
    pub fn starts_item(&self) -> bool {
        matches!(self, Self::Fn | Self::Struct)
    }

    /// Whether the token can only be the start of a statement, so that the parser can restart there after
    /// an error.
    pub fn starts_statement(&self) -> bool {
        matches!(self, Self::Let | Self::Result(_))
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
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Slash => write!(f, "/"),
            Token::Star => write!(f, "*"),
            Token::Ampersand => write!(f, "&"),
            Token::NotEqual => write!(f, "!="),
            Token::Equal => write!(f, "=="),
            Token::Greater => write!(f, ">"),
            Token::GreaterEqual => write!(f, ">="),
            Token::Less => write!(f, "<"),
            Token::LessEqual => write!(f, "<="),
            Token::And => write!(f, "and"),
            Token::Or => write!(f, "or"),
            Token::Not => write!(f, "!"),
            Token::Tilda => write!(f, "~"),
            Token::Bar => write!(f, "|"),
            Token::LeftShift => write!(f, "<<"),
            Token::RightShift => write!(f, ">>"),
            Token::Dot => write!(f, "."),
            Token::Let => write!(f, "let"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::Fn => write!(f, "fn"),
            Token::While => write!(f, "while"),
            Token::Loop => write!(f, "loop"),
            Token::As => write!(f, "as"),
            Token::Struct => write!(f, "struct"),
            Token::Result(depth) => write!(f, "result{}", "!".repeat(*depth)),
            Token::I8 => write!(f, "i8"),
            Token::U8 => write!(f, "u8"),
            Token::I32 => write!(f, "i32"),
            Token::U32 => write!(f, "u32"),
            Token::I64 => write!(f, "i64"),
            Token::U64 => write!(f, "u64"),
            Token::F32 => write!(f, "f32"),
            Token::F64 => write!(f, "f64"),
            Token::Bool => write!(f, "bool"),
            Token::IntLiteral((value, None)) => write!(f, "{value}"),
            Token::IntLiteral((value, Some(suffix))) => {
                write!(f, "{value}{}", format!("{suffix:?}").to_lowercase())
            }
            Token::FloatLiteral((value, suffix)) => {
                write!(
                    f,
                    "{:?}{}",
                    value.into_inner(),
                    format!("{suffix:?}").to_lowercase()
                )
            }
            Token::BoolLiteral(value) => write!(f, "{value}"),
            Token::StringLiteral(value) => write!(f, "{value:?}"),
            Token::Identifier(name) => write!(f, "{name}"),
        }
    }
}

impl Display for TokenError {
    /// Writes the error as a message for the user.
    ///
    /// # Arguments
    /// - `f`: the formatter to write to.
    ///
    /// # Returns
    /// `Err` if writing fails.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "invalid token"),
        }
    }
}

/// Reads an integer literal.
///
/// # Arguments
/// - `literal`: the literal, with its `0x` or `0b` and its suffix if it has them.
///
/// # Returns
/// The value and the suffix, or `Err` if the value does not fit in 64 bits.
fn parse_int(literal: &str) -> Result<(u64, Option<IntSuffix>), TokenError> {
    // neither letter is a hexadecimal digit
    let suffix_start = literal
        .find(['i', 'u'])
        .unwrap_or(literal.len());
    let (number, suffix) = literal.split_at(suffix_start);
    let suffix = match suffix {
        "" => None,
        "i8" => Some(IntSuffix::I8),
        "u8" => Some(IntSuffix::U8),
        "i32" => Some(IntSuffix::I32),
        "u32" => Some(IntSuffix::U32),
        "i64" => Some(IntSuffix::I64),
        "u64" => Some(IntSuffix::U64),
        _ => unreachable!("not matched by the token"),
    };

    let (digits, radix) = if let Some(digits) = number.strip_prefix("0x") {
        (digits, 16)
    } else if let Some(digits) = number.strip_prefix("0b") {
        (digits, 2)
    } else {
        (number, 10)
    };
    let value = u64::from_str_radix(digits, radix).map_err(|_| TokenError::Unknown)?;
    Ok((value, suffix))
}

/// Reads a float literal.
///
/// # Arguments
/// - `literal`: the literal, with its suffix if it has one.
///
/// # Returns
/// The nearest value of its type and the suffix, which is f32 if it has none, or `Err` if it is too large for
/// its type.
fn parse_float(literal: &str) -> Result<(NotNan<f64>, FloatSuffix), TokenError> {
    let (value, suffix) = if let Some(number) = literal.strip_suffix("f64") {
        (number.parse::<f64>(), FloatSuffix::F64)
    } else {
        let number = literal
            .strip_suffix("f32")
            .unwrap_or(literal);
        // an f64 in between would round twice
        (number.parse::<f32>().map(f64::from), FloatSuffix::F32)
    };

    let value = value.map_err(|_| TokenError::Unknown)?;
    if value.is_infinite() {
        return Err(TokenError::Unknown);
    }
    Ok((NotNan::new(value).map_err(|_| TokenError::Unknown)?, suffix))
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

/// Reads a char literal.
///
/// # Arguments
/// - `lex`: the lexer, at the literal.
///
/// # Returns
/// The character's code and the suffix of a u8, or `Err` if it isn't ASCII or its escape isn't a known one.
fn parse_char_literal(lex: &mut Lexer<Token>) -> Result<(u64, Option<IntSuffix>), TokenError> {
    let (mut chars, _) = inner_iter(lex);
    parse_char(&mut chars)?
        .filter(char::is_ascii)
        .map(|c| (c as u64, Some(IntSuffix::U8)))
        .ok_or(TokenError::Unknown)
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
