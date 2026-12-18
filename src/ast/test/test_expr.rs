use crate::ast::expr::BinaryOperator::*;
use crate::ast::expr::UnaryOperator::*;
use crate::ast::test_utils::binary;
use crate::ast::test_utils::ident;
use crate::ast::test_utils::int;
use crate::ast::test_utils::parens;
use crate::ast::test_utils::parse_expr;
use crate::ast::test_utils::unary;
use crate::ast::test_utils::var;
use crate::lexer::Token;

#[test]
fn test_primary() {
    assert_eq!(parse_expr(vec![Token::IntLiteral(1)]), Ok(int(1, 0).inner));
    assert_eq!(parse_expr(vec![ident("x")]), Ok(var("x", 0).inner));
}

#[test]
fn test_multiplication_binds_tighter_than_addition() {
    // 1 + 2 * 3
    let tokens = vec![Token::IntLiteral(1), Token::Plus, Token::IntLiteral(2), Token::Star, Token::IntLiteral(3)];
    let expected = binary(int(1, 0), Plus, 1, binary(int(2, 2), Times, 3, int(3, 4)));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_left_associative() {
    // 1 - 2 - 3
    let tokens = vec![Token::IntLiteral(1), Token::Minus, Token::IntLiteral(2), Token::Minus, Token::IntLiteral(3)];
    let expected = binary(binary(int(1, 0), Minus, 1, int(2, 2)), Minus, 3, int(3, 4));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_subtraction_of_identifier_and_literal() {
    // x - 1
    let tokens = vec![ident("x"), Token::Minus, Token::IntLiteral(1)];
    let expected = binary(var("x", 0), Minus, 1, int(1, 2));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_and_binds_tighter_than_or() {
    // a or b and c
    let tokens = vec![ident("a"), Token::Or, ident("b"), Token::And, ident("c")];
    let expected = binary(var("a", 0), Or, 1, binary(var("b", 2), And, 3, var("c", 4)));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_bitwise_or_binds_tighter_than_logical_and() {
    // a and b | c
    let tokens = vec![ident("a"), Token::And, ident("b"), Token::Bar, ident("c")];
    let expected = binary(var("a", 0), And, 1, binary(var("b", 2), BitwiseOr, 3, var("c", 4)));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_bitwise_precedence() {
    // a | b ^ c & d  ==  a | (b ^ (c & d))
    let tokens = vec![ident("a"), Token::Bar, ident("b"), Token::Carat, ident("c"), Token::Ampersand, ident("d")];
    let expected = binary(
        var("a", 0), BitwiseOr, 1,
        binary(var("b", 2), BitwiseXor, 3, binary(var("c", 4), BitwiseAnd, 5, var("d", 6))),
    );

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_comparison_binds_tighter_than_equality() {
    // a < b == c
    let tokens = vec![ident("a"), Token::Less, ident("b"), Token::Equal, ident("c")];
    let expected = binary(binary(var("a", 0), Less, 1, var("b", 2)), Equal, 3, var("c", 4));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_addition_binds_tighter_than_shift() {
    // a << b + c
    let tokens = vec![ident("a"), Token::LeftShift, ident("b"), Token::Plus, ident("c")];
    let expected = binary(var("a", 0), LeftShift, 1, binary(var("b", 2), Plus, 3, var("c", 4)));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_every_binary_operator() {
    let cases = [
        (Token::Plus, Plus), (Token::Minus, Minus), (Token::Star, Times), (Token::Slash, Divide),
        (Token::Percentage, Modulo), (Token::Greater, Greater), (Token::GreaterEqual, GreaterEqual),
        (Token::Less, Less), (Token::LessEqual, LessEqual), (Token::Equal, Equal), (Token::NotEqual, NotEqual),
        (Token::And, And), (Token::Or, Or), (Token::Bar, BitwiseOr), (Token::Ampersand, BitwiseAnd),
        (Token::Carat, BitwiseXor), (Token::LeftShift, LeftShift), (Token::RightShift, RightShift),
    ];

    for (token, operator) in cases {
        let tokens = vec![ident("a"), token.clone(), ident("b")];
        let expected = binary(var("a", 0), operator, 1, var("b", 2));
        assert_eq!(parse_expr(tokens), Ok(expected.inner), "operator: {token}");
    }
}

#[test]
fn test_unary_binds_tighter_than_binary() {
    // -x * y
    let tokens = vec![Token::Minus, ident("x"), Token::Star, ident("y")];
    let expected = binary(unary(Negative, 0, var("x", 1)), Times, 2, var("y", 3));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_nested_unary() {
    // !*~x
    let tokens = vec![Token::Not, Token::Star, Token::Tilda, ident("x")];
    let expected = unary(Not, 0, unary(Deref, 1, unary(BitwiseNot, 2, var("x", 3))));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_negative_literal() {
    // -1
    let tokens = vec![Token::Minus, Token::IntLiteral(1)];
    let expected = unary(Negative, 0, int(1, 1));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_parens_override_precedence() {
    // (1 + 2) * 3
    let tokens = vec![
        Token::LeftParen, Token::IntLiteral(1), Token::Plus, Token::IntLiteral(2), Token::RightParen,
        Token::Star, Token::IntLiteral(3),
    ];
    let expected = binary(parens(binary(int(1, 1), Plus, 2, int(2, 3)), 0..=4), Times, 5, int(3, 6));

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_nested_parens() {
    // ((x))
    let tokens = vec![Token::LeftParen, Token::LeftParen, ident("x"), Token::RightParen, Token::RightParen];
    let expected = parens(parens(var("x", 2), 1..=3), 0..=4);

    assert_eq!(parse_expr(tokens), Ok(expected.inner));
}

#[test]
fn test_missing_right_operand_fails() {
    // 1 +
    assert!(parse_expr(vec![Token::IntLiteral(1), Token::Plus]).is_err());
}

#[test]
fn test_unclosed_parens_fails() {
    // (1
    assert!(parse_expr(vec![Token::LeftParen, Token::IntLiteral(1)]).is_err());
}

#[test]
fn test_adjacent_operands_fail() {
    // 1 2
    assert!(parse_expr(vec![Token::IntLiteral(1), Token::IntLiteral(2)]).is_err());
}

#[test]
fn test_empty_input_fails() {
    assert!(parse_expr(vec![]).is_err());
}
