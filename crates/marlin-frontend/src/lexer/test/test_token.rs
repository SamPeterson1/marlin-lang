// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the tokens.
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

use std::assert_eq;

use logos::Logos;
use strum::VariantArray;

use super::Position;
use super::Token;
use super::TokenError;
use super::TokenKind;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

#[test]
fn test_lexer() {
    let char_literal = |c: u8| Ok(Token::IntLiteral((c.into(), Some(IntSuffix::U8))));
    let token_cases: Vec<(Vec<&str>, Vec<Result<Token, TokenError>>)> = vec![
        (vec![";"], vec![Ok(Token::Semicolon)]),
        (vec!["void"], vec![Ok(Token::Void)]),
        (vec!["%"], vec![Ok(Token::Percentage)]),
        (vec!["^"], vec![Ok(Token::Carat)]),
        (vec![":"], vec![Ok(Token::Colon)]),
        (vec![","], vec![Ok(Token::Comma)]),
        (vec!["="], vec![Ok(Token::Assignment)]),
        (vec!["->"], vec![Ok(Token::Arrow)]),
        (vec!["{"], vec![Ok(Token::LeftCurly)]),
        (vec!["}"], vec![Ok(Token::RightCurly)]),
        (vec!["["], vec![Ok(Token::LeftSquare)]),
        (vec!["]"], vec![Ok(Token::RightSquare)]),
        (vec!["("], vec![Ok(Token::LeftParen)]),
        (vec![")"], vec![Ok(Token::RightParen)]),
        (vec!["+"], vec![Ok(Token::Plus)]),
        (vec!["-"], vec![Ok(Token::Minus)]),
        (vec!["/"], vec![Ok(Token::Slash)]),
        (vec!["*"], vec![Ok(Token::Star)]),
        (vec!["&"], vec![Ok(Token::Ampersand)]),
        (vec!["!="], vec![Ok(Token::NotEqual)]),
        (vec!["=="], vec![Ok(Token::Equal)]),
        (vec![">"], vec![Ok(Token::Greater)]),
        (vec![">="], vec![Ok(Token::GreaterEqual)]),
        (vec!["<"], vec![Ok(Token::Less)]),
        (vec!["<="], vec![Ok(Token::LessEqual)]),
        (vec!["and"], vec![Ok(Token::And)]),
        (vec!["or"], vec![Ok(Token::Or)]),
        (vec!["!"], vec![Ok(Token::Not)]),
        (vec!["~"], vec![Ok(Token::Tilda)]),
        (vec!["|"], vec![Ok(Token::Bar)]),
        (vec!["<<"], vec![Ok(Token::LeftShift)]),
        (vec![">>"], vec![Ok(Token::RightShift)]),
        (vec!["."], vec![Ok(Token::Dot)]),
        (vec!["let"], vec![Ok(Token::Let)]),
        (vec!["if"], vec![Ok(Token::If)]),
        (vec!["else"], vec![Ok(Token::Else)]),
        (vec!["fn"], vec![Ok(Token::Fn)]),
        (vec!["while"], vec![Ok(Token::While)]),
        (vec!["loop"], vec![Ok(Token::Loop)]),
        (vec!["as"], vec![Ok(Token::As)]),
        (vec!["struct"], vec![Ok(Token::Struct)]),
        (vec!["result"], vec![Ok(Token::Result(0))]),
        (vec!["result!"], vec![Ok(Token::Result(1))]),
        (vec!["result!!!"], vec![Ok(Token::Result(3))]),
        (vec!["i8"], vec![Ok(Token::I8)]),
        (vec!["u8"], vec![Ok(Token::U8)]),
        (vec!["i32"], vec![Ok(Token::I32)]),
        (vec!["u32"], vec![Ok(Token::U32)]),
        (vec!["i64"], vec![Ok(Token::I64)]),
        (vec!["u64"], vec![Ok(Token::U64)]),
        (vec!["f32"], vec![Ok(Token::F32)]),
        (vec!["f64"], vec![Ok(Token::F64)]),
        (vec!["bool"], vec![Ok(Token::Bool)]),
        (vec!["124"], vec![Ok(Token::IntLiteral((124, None)))]),
        (
            vec!["-", "7"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral((7, None)))],
        ),
        (vec!["0"], vec![Ok(Token::IntLiteral((0, None)))]),
        (
            vec!["-", "0"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral((0, None)))],
        ),
        (vec!["0124"], vec![Ok(Token::IntLiteral((124, None)))]),
        (
            vec!["-", "0124"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral((124, None)))],
        ),
        (
            vec!["9223372036854775807"],
            vec![Ok(Token::IntLiteral((i64::MAX as u64, None)))],
        ),
        (
            vec!["-", "9223372036854775808"],
            vec![
                Ok(Token::Minus),
                Ok(Token::IntLiteral((9223372036854775808, None))),
            ],
        ),
        (
            vec!["9223372036854775808"],
            vec![Ok(Token::IntLiteral((9223372036854775808, None)))],
        ),
        (
            vec!["18446744073709551615"],
            vec![Ok(Token::IntLiteral((u64::MAX, None)))],
        ),
        (vec!["18446744073709551616"], vec![Err(TokenError::Unknown)]),
        (vec!["0x0"], vec![Ok(Token::IntLiteral((0, None)))]),
        (
            vec!["0x58020aBF"],
            vec![Ok(Token::IntLiteral((0x58020abf, None)))],
        ),
        (
            vec!["0xffffffffffffffff"],
            vec![Ok(Token::IntLiteral((u64::MAX, None)))],
        ),
        (vec!["0x10000000000000000"], vec![Err(TokenError::Unknown)]),
        (
            vec!["5i8"],
            vec![Ok(Token::IntLiteral((5, Some(IntSuffix::I8))))],
        ),
        (
            vec!["0u8"],
            vec![Ok(Token::IntLiteral((0, Some(IntSuffix::U8))))],
        ),
        (
            vec!["5i32"],
            vec![Ok(Token::IntLiteral((5, Some(IntSuffix::I32))))],
        ),
        (
            vec!["0xffu32"],
            vec![Ok(Token::IntLiteral((0xff, Some(IntSuffix::U32))))],
        ),
        (
            vec!["0b11i64"],
            vec![Ok(Token::IntLiteral((3, Some(IntSuffix::I64))))],
        ),
        (
            vec!["18446744073709551615u64"],
            vec![Ok(Token::IntLiteral((u64::MAX, Some(IntSuffix::U64))))],
        ),
        // the nearest f32, not the nearest f64
        (
            vec!["0.1f32"],
            vec![Ok(Token::FloatLiteral((
                f64::from(0.1f32).try_into().unwrap(),
                FloatSuffix::F32,
            )))],
        ),
        // an f32 is the default
        (
            vec!["0.1"],
            vec![Ok(Token::FloatLiteral((
                f64::from(0.1f32).try_into().unwrap(),
                FloatSuffix::F32,
            )))],
        ),
        (vec!["0b0"], vec![Ok(Token::IntLiteral((0, None)))]),
        (vec!["0b0101"], vec![Ok(Token::IntLiteral((5, None)))]),
        (
            vec!["x", "-", "1"],
            vec![
                Ok(Token::Identifier("x".to_string())),
                Ok(Token::Minus),
                Ok(Token::IntLiteral((1, None))),
            ],
        ),
        (
            vec!["-", "-", "0124"],
            vec![
                Ok(Token::Minus),
                Ok(Token::Minus),
                Ok(Token::IntLiteral((124, None))),
            ],
        ),
        (
            vec!["1000000000000000000000"],
            vec![Err(TokenError::Unknown)],
        ),
        (
            vec!["0.0f64"],
            vec![Ok(Token::FloatLiteral((
                0.0.try_into().unwrap(),
                FloatSuffix::F64,
            )))],
        ),
        (
            vec!["-", "0.0f64"],
            vec![
                Ok(Token::Minus),
                Ok(Token::FloatLiteral((
                    0.0.try_into().unwrap(),
                    FloatSuffix::F64,
                ))),
            ],
        ),
        (
            vec!["14.012f64"],
            vec![Ok(Token::FloatLiteral((
                14.012.try_into().unwrap(),
                FloatSuffix::F64,
            )))],
        ),
        (
            vec!["-", "9.21f64"],
            vec![
                Ok(Token::Minus),
                Ok(Token::FloatLiteral((
                    9.21.try_into().unwrap(),
                    FloatSuffix::F64,
                ))),
            ],
        ),
        (
            vec!["-", "-", "9.21f64"],
            vec![
                Ok(Token::Minus),
                Ok(Token::Minus),
                Ok(Token::FloatLiteral((
                    9.21.try_into().unwrap(),
                    FloatSuffix::F64,
                ))),
            ],
        ),
        (vec!["true"], vec![Ok(Token::BoolLiteral(true))]),
        (
            vec!["True"],
            vec![Ok(Token::Identifier("True".to_string()))],
        ),
        (vec!["false"], vec![Ok(Token::BoolLiteral(false))]),
        (
            vec!["False"],
            vec![Ok(Token::Identifier("False".to_string()))],
        ),
        (vec!["'a'"], vec![char_literal(b'a')]),
        (vec!["'\\n'"], vec![char_literal(b'\n')]),
        (vec!["'\\t'"], vec![char_literal(b'\t')]),
        (vec!["'\\r'"], vec![char_literal(b'\r')]),
        (vec!["'\\0'"], vec![char_literal(b'\0')]),
        (vec!["'\"'"], vec![char_literal(b'"')]),
        (vec!["' '"], vec![char_literal(b' ')]),
        (vec!["'\\''"], vec![char_literal(b'\'')]),
        (vec!["'\\\"'"], vec![char_literal(b'"')]),
        (vec!["'\\\\'"], vec![char_literal(b'\\')]),
        (vec!["'\\o'"], vec![Err(TokenError::Unknown)]),
        (
            vec![r#""""#],
            vec![Ok(Token::StringLiteral("".to_string()))],
        ),
        (
            vec![r#""\"hello\"""#],
            vec![Ok(Token::StringLiteral(r#""hello""#.to_string()))],
        ),
        (
            vec![r#""line1\nline2""#],
            vec![Ok(Token::StringLiteral("line1\nline2".to_string()))],
        ),
        (
            vec![r#""tabs\treturns\rslashes\\quotes\'doublequotes\"""#],
            vec![Ok(Token::StringLiteral(
                "tabs\treturns\rslashes\\quotes\'doublequotes\"".to_string(),
            ))],
        ),
        (
            vec![r#""nul\0 it's""#],
            vec![Ok(Token::StringLiteral("nul\0 it's".to_string()))],
        ),
        (
            vec!["_my_var123"],
            vec![Ok(Token::Identifier("_my_var123".to_string()))],
        ),
        (
            vec!["true_dat"],
            vec![Ok(Token::Identifier("true_dat".to_string()))],
        ),
        (
            vec!["falsey"],
            vec![Ok(Token::Identifier("falsey".to_string()))],
        ),
        (
            vec!["voidptr"],
            vec![Ok(Token::Identifier("voidptr".to_string()))],
        ),
        (
            vec!["let_assignment"],
            vec![Ok(Token::Identifier("let_assignment".to_string()))],
        ),
        (
            vec!["0", "invalid_ident"],
            vec![
                Ok(Token::IntLiteral((0, None))),
                Ok(Token::Identifier("invalid_ident".to_string())),
            ],
        ),
        (
            vec!["iden", "`", "tifier"],
            vec![
                Ok(Token::Identifier("iden".to_string())),
                Err(TokenError::Unknown),
                Ok(Token::Identifier("tifier".to_string())),
            ],
        ),
    ];

    // so that a new token can't be left out of the cases
    for kind in TokenKind::VARIANTS {
        assert!(
            token_cases
                .iter()
                .flat_map(|(_, tokens)| tokens)
                .flatten()
                .any(|token| TokenKind::from(token) == *kind),
            "no case for {kind:?}"
        );
    }

    let mut input = String::new();
    for (literals, _) in &token_cases {
        if !input.is_empty() {
            input.push(' ');
        }
        input.push_str(&literals.join(""));
    }

    let mut lexer = Token::lexer(&input).spanned();
    let mut cursor = 0;

    for (literals, expected_tokens) in token_cases {
        let combined_chunk = literals.join("");

        for (literal_piece, expected_variant) in literals.iter().zip(expected_tokens) {
            let start = cursor;
            let end = start + literal_piece.len();

            let actual = lexer.next().expect(&format!(
                "Lexer ended early. Expected to find '{literal_piece}' inside chunk '{combined_chunk}' at {start}..{end}"
            ));

            assert_eq!(
                actual,
                (expected_variant, start..end),
                "Token or Span mismatch inside chunk: \"{combined_chunk}\""
            );

            cursor = end;
        }

        cursor += 1;
    }

    assert_eq!(lexer.next(), None);
}

#[test]
fn test_adjacent_tokens() {
    let identifier = |name: &str| Token::Identifier(name.to_string());
    let int = |value| Token::IntLiteral((value, None));
    let cases = [
        // the longest operator wins
        ("<<=", vec![Token::LeftShift, Token::Assignment]),
        (">>=", vec![Token::RightShift, Token::Assignment]),
        (">>>", vec![Token::RightShift, Token::Greater]),
        ("===", vec![Token::Equal, Token::Assignment]),
        ("!==", vec![Token::NotEqual, Token::Assignment]),
        ("!!=", vec![Token::Not, Token::NotEqual]),
        // a digit that its base does not have starts another token
        (
            "0b12",
            vec![Token::IntLiteral((1, None)), Token::IntLiteral((2, None))],
        ),
        ("0xfg", vec![Token::IntLiteral((15, None)), identifier("g")]),
        // so does a suffix that isn't a type
        ("5u3", vec![int(5), identifier("u3")]),
        ("5i", vec![int(5), identifier("i")]),
        (
            "5u32x",
            vec![
                Token::IntLiteral((5, Some(IntSuffix::U32))),
                identifier("x"),
            ],
        ),
        // the f is a digit
        ("0x5f32", vec![int(0x5f32)]),
        ("0x", vec![Token::IntLiteral((0, None)), identifier("x")]),
        ("-->", vec![Token::Minus, Token::Arrow]),
        ("<-", vec![Token::Less, Token::Minus]),
        // `result` takes every `!` that touches it, even from a `!=`
        ("result!=", vec![Token::Result(1), Token::Assignment]),
        ("result !", vec![Token::Result(0), Token::Not]),
        // no space is needed around punctuation, or after a number
        (
            "f(a,b)",
            vec![
                identifier("f"),
                Token::LeftParen,
                identifier("a"),
                Token::Comma,
                identifier("b"),
                Token::RightParen,
            ],
        ),
        (
            "1.5f64x",
            vec![
                Token::FloatLiteral((1.5.try_into().unwrap(), FloatSuffix::F64)),
                identifier("x"),
            ],
        ),
    ];

    for (source, expected) in cases {
        let tokens: Result<Vec<_>, _> = Token::lexer(source).collect();
        assert_eq!(tokens, Ok(expected), "{source}");
    }
}

#[test]
fn test_keyword_in_identifier() {
    let keywords = [
        "void", "and", "or", "let", "if", "else", "fn", "while", "loop", "as", "struct", "result",
        "i8", "u8", "i32", "u32", "i64", "u64", "f32", "f64", "bool", "true", "false",
    ];

    for keyword in keywords {
        for name in [
            format!("{keyword}x"),
            format!("{keyword}_"),
            format!("{keyword}1"),
            format!("x{keyword}"),
            keyword.to_uppercase(),
        ] {
            let tokens: Vec<_> = Token::lexer(&name).collect();
            assert_eq!(tokens, [Ok(Token::Identifier(name.clone()))], "{name}");
        }
    }
}

#[test]
fn test_invalid_tokens() {
    let error = || Err(TokenError::Unknown);
    let cases = [
        // characters that start no token
        ("@#", vec![(error(), 0..1), (error(), 1..2)]),
        ("é", vec![(error(), 0..2)]),
        // a float needs digits on both sides of its `.`, or the `.` is a token of its own
        (
            "1.",
            vec![
                (Ok(Token::IntLiteral((1, None))), 0..1),
                (Ok(Token::Dot), 1..2),
            ],
        ),
        (
            ".5",
            vec![
                (Ok(Token::Dot), 0..1),
                (Ok(Token::IntLiteral((5, None))), 1..2),
            ],
        ),
        // too large for an f32, but not for an f64
        (
            "1000000000000000000000000000000000000000.0f32",
            vec![(error(), 0..45)],
        ),
        (
            "1000000000000000000000000000000000000000.0",
            vec![(error(), 0..42)],
        ),
        // a char literal has exactly one character
        ("''", vec![(error(), 0..1), (error(), 1..2)]),
        (
            "'ab'",
            vec![
                (error(), 0..2),
                (Ok(Token::Identifier("b".to_string())), 2..3),
                (error(), 3..4),
            ],
        ),
        // only ASCII characters have a u8
        ("'é'", vec![(error(), 0..4)]),
        // unknown escapes
        (r"'\q'", vec![(error(), 0..4)]),
        (r#""a\qb""#, vec![(error(), 0..6)]),
        // literals can't span lines
        ("'\n'", vec![(error(), 0..1), (error(), 2..3)]),
        (
            "\"a\nb\"",
            vec![
                (error(), 0..2),
                (Ok(Token::Identifier("b".to_string())), 3..4),
                (error(), 4..5),
            ],
        ),
        // unterminated literals
        ("'a", vec![(error(), 0..2)]),
        (r"'\", vec![(error(), 0..2)]),
        (r#""abc"#, vec![(error(), 0..4)]),
        (r#""\""#, vec![(error(), 0..3)]),
    ];

    for (source, expected) in cases {
        let tokens: Vec<_> = Token::lexer(source).spanned().collect();
        assert_eq!(tokens, expected, "{source}");
    }
}

#[test]
fn test_display() {
    let cases = [
        (Token::Semicolon, ";"),
        (Token::Void, "void"),
        (Token::Percentage, "%"),
        (Token::Carat, "^"),
        (Token::Colon, ":"),
        (Token::Comma, ","),
        (Token::Assignment, "="),
        (Token::Arrow, "->"),
        (Token::LeftCurly, "{"),
        (Token::RightCurly, "}"),
        (Token::LeftSquare, "["),
        (Token::RightSquare, "]"),
        (Token::LeftParen, "("),
        (Token::RightParen, ")"),
        (Token::Plus, "+"),
        (Token::Let, "let"),
        (Token::Result(2), "result!!"),
        (Token::IntLiteral((5, None)), "5"),
        (Token::IntLiteral((5, Some(IntSuffix::I64))), "5i64"),
        (Token::StringLiteral("a\n".to_string()), r#""a\n""#),
        (Token::Identifier("a".to_string()), "a"),
    ];

    for (token, expected) in cases {
        assert_eq!(token.to_string(), expected);
    }

    assert_eq!(Position { line: 2, char: 13 }.to_string(), "3:14");
}

#[test]
fn test_whitespace() {
    let mut input = " \t\n\t\n \t\n \r\r \r\n  \n".to_string();
    let len = input.len();
    input.push_str("void");
    let expected_span = len..input.len();

    let mut lexer = Token::lexer(&input).spanned();

    assert_eq!(lexer.next(), Some((Ok(Token::Void), expected_span)));
    assert_eq!(lexer.next(), None);
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
