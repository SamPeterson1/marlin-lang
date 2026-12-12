use crate::{
    ast::{
        Expr, IfExpr, PrimaryExpr,
        expr::BinaryOperator::Less,
        test_utils::{node, binary, block_expr, boxed, expr_node, ident, int, parse_node, primary, sp, statement, var},
    },
    lexer::Token,
};

#[test]
fn test_if() {
    // if x { y; }
    let tokens = vec![
        Token::If, ident("x"),
        Token::LeftCurly, ident("y"), Token::Semicolon, Token::RightCurly,
        Token::Semicolon,
    ];

    let if_expr = IfExpr {
        condition: boxed(var("x", 1)),
        success: boxed(expr_node(block_expr(vec![statement(expr_node(var("y", 3)), 4)], 2..=5))),
        fail: None,
    };
    let expected = expr_node(sp(Expr::If(node(if_expr, 0..=5)), 0..=5));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_if_else() {
    // if a < 1 {} else {}
    let tokens = vec![
        Token::If, ident("a"), Token::Less, Token::IntLiteral(1),
        Token::LeftCurly, Token::RightCurly,
        Token::Else, Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let if_expr = IfExpr {
        condition: boxed(binary(var("a", 1), Less, 2, int(1, 3))),
        success: boxed(expr_node(block_expr(vec![], 4..=5))),
        fail: Some(boxed(expr_node(block_expr(vec![], 7..=8)))),
    };
    let expected = expr_node(sp(Expr::If(node(if_expr, 0..=8)), 0..=8));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_else_if_chain() {
    // if a {} else if b {} else {}
    let tokens = vec![
        Token::If, ident("a"), Token::LeftCurly, Token::RightCurly,
        Token::Else, Token::If, ident("b"), Token::LeftCurly, Token::RightCurly,
        Token::Else, Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let else_if = IfExpr {
        condition: boxed(var("b", 6)),
        success: boxed(expr_node(block_expr(vec![], 7..=8))),
        fail: Some(boxed(expr_node(block_expr(vec![], 10..=11)))),
    };
    let if_expr = IfExpr {
        condition: boxed(var("a", 1)),
        success: boxed(expr_node(block_expr(vec![], 2..=3))),
        fail: Some(boxed(expr_node(sp(Expr::If(node(else_if, 5..=11)), 5..=11)))),
    };
    let expected = expr_node(sp(Expr::If(node(if_expr, 0..=11)), 0..=11));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_parenthesized_condition() {
    // if (x) {}
    let tokens = vec![
        Token::If, Token::LeftParen, ident("x"), Token::RightParen, Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    assert!(parse_node(tokens).is_ok());
}

#[test]
fn test_if_as_value() {
    // y = if x { result 1; } else { result 2; }
    let tokens = vec![
        ident("y"), Token::Assignment,
        Token::If, ident("x"),
        Token::LeftCurly, Token::Result, Token::IntLiteral(1), Token::Semicolon, Token::RightCurly,
        Token::Else,
        Token::LeftCurly, Token::Result, Token::IntLiteral(2), Token::Semicolon, Token::RightCurly,
        Token::Semicolon,
    ];

    assert!(parse_node(tokens).is_ok());
}

#[test]
fn test_if_without_block_fails() {
    // if x y;
    let tokens = vec![Token::If, ident("x"), ident("y"), Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_else_without_block_fails() {
    // if x {} else
    let tokens = vec![Token::If, ident("x"), Token::LeftCurly, Token::RightCurly, Token::Else, Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}
