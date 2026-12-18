use chumsky::Parser;

use crate::ast::Literal;
use crate::ast::LiteralExpr;
use crate::ast::test_utils::input;
use crate::ast::test_utils::literal;
use crate::lexer::Token;

fn parse(token: Token) -> Option<LiteralExpr> {
    let (input, _) = input([token].into_iter());
    LiteralExpr::parser().parse(input).into_output()
}

#[test]
fn test_int_literal() {
    assert_eq!(parse(Token::IntLiteral(10)), Some(literal(Literal::Int(10), 0).inner));
}

#[test]
fn test_int_literal_above_i64_max() {
    assert_eq!(parse(Token::IntLiteral(u64::MAX)), Some(literal(Literal::Int(u64::MAX), 0).inner));
}

#[test]
fn test_double_literal() {
    assert_eq!(
        parse(Token::DoubleLiteral(10.5.try_into().unwrap())),
        Some(literal(Literal::Double(10.5), 0).inner)
    );
}

#[test]
fn test_bool_literal() {
    assert_eq!(parse(Token::BoolLiteral(true)), Some(literal(Literal::Bool(true), 0).inner));
}

#[test]
fn test_char_literal() {
    assert_eq!(parse(Token::CharLiteral('a')), Some(literal(Literal::Char('a'), 0).inner));
}

#[test]
fn test_string_literal() {
    assert_eq!(
        parse(Token::StringLiteral("hello".to_string())),
        Some(literal(Literal::String("hello".to_string()), 0).inner)
    );
}

#[test]
fn test_non_literal_fails() {
    assert_eq!(parse(Token::Identifier("x".to_string())), None);
}
