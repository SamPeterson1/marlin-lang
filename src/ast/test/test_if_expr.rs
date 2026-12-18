use crate::ast::Expr;
use crate::ast::IfExpr;
use crate::ast::expr::BinaryOperator::Less;
use crate::ast::if_expr::IfBranch;
use crate::ast::test_utils::binary;
use crate::ast::test_utils::block;
use crate::ast::test_utils::boxed;
use crate::ast::test_utils::expr_node;
use crate::ast::test_utils::ident;
use crate::ast::test_utils::int;
use crate::ast::test_utils::node;
use crate::ast::test_utils::parse_node;
use crate::ast::test_utils::sp;
use crate::ast::test_utils::statement;
use crate::ast::test_utils::var;
use crate::lexer::Token;

#[test]
fn test_if() {
    // if x { y; }
    let tokens = vec![
        Token::If, ident("x"),
        Token::LeftCurly, ident("y"), Token::Semicolon, Token::RightCurly,
        Token::Semicolon,
    ];

    let if_expr = IfExpr {
        branches: vec![IfBranch { condition: boxed(var("x", 1)), body: block(vec![statement(expr_node(var("y", 3)), 4)], 2..=5) }],
        otherwise: None,
        parsed_type: None,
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
        branches: vec![IfBranch { condition: boxed(binary(var("a", 1), Less, 2, int(1, 3))), body: block(vec![], 4..=5) }],
        otherwise: Some(block(vec![], 7..=8)),
        parsed_type: None,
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

    let if_expr = IfExpr {
        branches: vec![
            IfBranch { condition: boxed(var("a", 1)), body: block(vec![], 2..=3) },
            IfBranch { condition: boxed(var("b", 6)), body: block(vec![], 7..=8) },
        ],
        otherwise: Some(block(vec![], 10..=11)),
        parsed_type: None,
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
        Token::LeftCurly, Token::Result(0), Token::IntLiteral(1), Token::Semicolon, Token::RightCurly,
        Token::Else,
        Token::LeftCurly, Token::Result(0), Token::IntLiteral(2), Token::Semicolon, Token::RightCurly,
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
