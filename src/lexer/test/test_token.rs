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
        (vec!["let"], vec![Ok(Token::Let)]),
        (vec!["if"], vec![Ok(Token::If)]),
        (vec!["else"], vec![Ok(Token::Else)]),
        (vec!["fn"], vec![Ok(Token::Fn)]),
        (vec!["while"], vec![Ok(Token::While)]),
        (vec!["loop"], vec![Ok(Token::Loop)]),
        (vec!["alloc"], vec![Ok(Token::Alloc)]),
        (vec!["result"], vec![Ok(Token::Result(0))]),
        (vec!["result!"], vec![Ok(Token::Result(1))]),
        (vec!["result!!!"], vec![Ok(Token::Result(3))]),
        (vec!["int"], vec![Ok(Token::Int)]),
        (vec!["double"], vec![Ok(Token::Double)]),
        (vec!["bool"], vec![Ok(Token::Bool)]),
        (vec!["char"], vec![Ok(Token::Char)]),
        (vec!["124"], vec![Ok(Token::IntLiteral(124))]),
        (
            vec!["-", "7"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral(7))],
        ),
        (vec!["0"], vec![Ok(Token::IntLiteral(0))]),
        (
            vec!["-", "0"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral(0))],
        ),
        (vec!["0124"], vec![Ok(Token::IntLiteral(124))]),
        (
            vec!["-", "0124"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral(124))],
        ),
        (
            vec!["9223372036854775807"],
            vec![Ok(Token::IntLiteral(i64::MAX as u64))],
        ),
        (
            vec!["-", "9223372036854775808"],
            vec![Ok(Token::Minus), Ok(Token::IntLiteral(9223372036854775808))],
        ),
        (
            vec!["9223372036854775808"],
            vec![Ok(Token::IntLiteral(9223372036854775808))],
        ),
        (
            vec!["18446744073709551615"],
            vec![Ok(Token::IntLiteral(u64::MAX))],
        ),
        (vec!["18446744073709551616"], vec![Err(TokenError::Unknown)]),
        (
            vec!["x", "-", "1"],
            vec![
                Ok(Token::Identifier("x".to_string())),
                Ok(Token::Minus),
                Ok(Token::IntLiteral(1)),
            ],
        ),
        (
            vec!["-", "-", "0124"],
            vec![
                Ok(Token::Minus),
                Ok(Token::Minus),
                Ok(Token::IntLiteral(124)),
            ],
        ),
        (
            vec!["1000000000000000000000"],
            vec![Err(TokenError::Unknown)],
        ),
        (
            vec!["0.0"],
            vec![Ok(Token::DoubleLiteral(0.0.try_into().unwrap()))],
        ),
        (
            vec!["-", "0.0"],
            vec![
                Ok(Token::Minus),
                Ok(Token::DoubleLiteral(0.0.try_into().unwrap())),
            ],
        ),
        (
            vec!["14.012"],
            vec![Ok(Token::DoubleLiteral(14.012.try_into().unwrap()))],
        ),
        (
            vec!["-", "9.21"],
            vec![
                Ok(Token::Minus),
                Ok(Token::DoubleLiteral(9.21.try_into().unwrap())),
            ],
        ),
        (
            vec!["-", "-", "9.21"],
            vec![
                Ok(Token::Minus),
                Ok(Token::Minus),
                Ok(Token::DoubleLiteral(9.21.try_into().unwrap())),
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
        (vec!["'a'"], vec![Ok(Token::CharLiteral('a'))]),
        (vec!["'\\n'"], vec![Ok(Token::CharLiteral('\n'))]),
        (vec!["'\\t'"], vec![Ok(Token::CharLiteral('\t'))]),
        (vec!["'\\r'"], vec![Ok(Token::CharLiteral('\r'))]),
        (vec!["'\\0'"], vec![Ok(Token::CharLiteral('\0'))]),
        (vec!["'\"'"], vec![Ok(Token::CharLiteral('"'))]),
        (vec!["' '"], vec![Ok(Token::CharLiteral(' '))]),
        (vec!["'\\''"], vec![Ok(Token::CharLiteral('\''))]),
        (vec!["'\\\"'"], vec![Ok(Token::CharLiteral('"'))]),
        (vec!["'\\\\'"], vec![Ok(Token::CharLiteral('\\'))]),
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
                Ok(Token::IntLiteral(0)),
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
    let cases = [
        // the longest operator wins
        ("<<=", vec![Token::LeftShift, Token::Assignment]),
        (">>=", vec![Token::RightShift, Token::Assignment]),
        (">>>", vec![Token::RightShift, Token::Greater]),
        ("===", vec![Token::Equal, Token::Assignment]),
        ("!==", vec![Token::NotEqual, Token::Assignment]),
        ("!!=", vec![Token::Not, Token::NotEqual]),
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
            "1.5x",
            vec![
                Token::DoubleLiteral(1.5.try_into().unwrap()),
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
        "void", "and", "or", "let", "if", "else", "fn", "while", "loop", "alloc", "result", "int",
        "double", "bool", "char", "true", "false",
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
        // a double needs digits on both sides of its `.`
        (
            "1.",
            vec![(Ok(Token::IntLiteral(1)), 0..1), (error(), 1..2)],
        ),
        (
            ".5",
            vec![(error(), 0..1), (Ok(Token::IntLiteral(5)), 1..2)],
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
        // unknown escapes
        (r"'\q'", vec![(error(), 0..4)]),
        (r#""a\qb""#, vec![(error(), 0..6)]),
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
        // the rest are shown as their variant
        (Token::Plus, "Plus"),
        (Token::IntLiteral(5), "IntLiteral(5)"),
    ];

    for (token, expected) in cases {
        assert_eq!(token.to_string(), expected);
    }

    assert_eq!(Position::new(3, 14).to_string(), "3:14");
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
