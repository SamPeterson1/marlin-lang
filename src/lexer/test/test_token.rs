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

use super::Token;
use super::TokenError;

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
        (vec!["::"], vec![Ok(Token::DoubleColon)]),
        (vec!["."], vec![Ok(Token::Dot)]),
        (vec![","], vec![Ok(Token::Comma)]),
        (vec!["="], vec![Ok(Token::Assignment)]),
        (vec!["$"], vec![Ok(Token::DollarSign)]),
        (vec!["->"], vec![Ok(Token::Arrow)]),
        (vec!["{"], vec![Ok(Token::LeftCurly)]),
        (vec!["}"], vec![Ok(Token::RightCurly)]),
        (vec!["["], vec![Ok(Token::LeftSquare)]),
        (vec!["]"], vec![Ok(Token::RightSquare)]),
        (vec!["("], vec![Ok(Token::LeftParen)]),
        (vec![")"], vec![Ok(Token::RightParen)]),
        (vec!["from"], vec![Ok(Token::From)]),
        (vec!["require"], vec![Ok(Token::Require)]),
        (vec!["scope"], vec![Ok(Token::Scope)]),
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
        (vec!["as"], vec![Ok(Token::As)]),
        (vec!["extern"], vec![Ok(Token::Extern)]),
        (vec!["new"], vec![Ok(Token::New)]),
        (vec!["let"], vec![Ok(Token::Let)]),
        (vec!["delete"], vec![Ok(Token::Delete)]),
        (vec!["if"], vec![Ok(Token::If)]),
        (vec!["else"], vec![Ok(Token::Else)]),
        (vec!["for"], vec![Ok(Token::For)]),
        (vec!["fn"], vec![Ok(Token::Fn)]),
        (vec!["while"], vec![Ok(Token::While)]),
        (vec!["loop"], vec![Ok(Token::Loop)]),
        (vec!["break"], vec![Ok(Token::Break)]),
        (vec!["result"], vec![Ok(Token::Result(0))]),
        (vec!["result!"], vec![Ok(Token::Result(1))]),
        (vec!["result!!!"], vec![Ok(Token::Result(3))]),
        (vec!["return"], vec![Ok(Token::Return)]),
        (vec!["impl"], vec![Ok(Token::Impl)]),
        (vec!["int"], vec![Ok(Token::Int)]),
        (vec!["double"], vec![Ok(Token::Double)]),
        (vec!["bool"], vec![Ok(Token::Bool)]),
        (vec!["char"], vec![Ok(Token::Char)]),
        (vec!["struct"], vec![Ok(Token::Struct)]),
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
