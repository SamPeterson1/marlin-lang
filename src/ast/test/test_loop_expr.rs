use crate::ast::ASTNode;
use crate::ast::AssignmentExpr;
use crate::ast::DeclarationExpr;
use crate::ast::Expr;
use crate::ast::LoopExpr;
use crate::ast::ParsedTypeEnum;
use crate::ast::expr::BinaryOperator::Less;
use crate::ast::expr::BinaryOperator::Plus;
use crate::ast::test_utils::binary;
use crate::ast::test_utils::block;
use crate::ast::test_utils::boxed;
use crate::ast::test_utils::expr_node;
use crate::ast::test_utils::ident;
use crate::ast::test_utils::int;
use crate::ast::test_utils::node;
use crate::ast::test_utils::parse_node;
use crate::ast::test_utils::parsed_type;
use crate::ast::test_utils::sp;
use crate::ast::test_utils::statement;
use crate::ast::test_utils::var;
use crate::ast::test_utils::var_expr;
use crate::lexer::Token;

fn loop_node(loop_expr: LoopExpr, range: std::ops::RangeInclusive<usize>) -> ASTNode {
    expr_node(sp(Expr::Loop(node(loop_expr, range.clone())), range)).inner
}

#[test]
fn test_loop() {
    // loop { x; }
    let tokens = vec![Token::Loop, Token::LeftCurly, ident("x"), Token::Semicolon, Token::RightCurly, Token::Semicolon];

    let expected = loop_node(LoopExpr {
        initial: None,
        condition: None,
        increment: None,
        body: block(vec![statement(expr_node(var("x", 2)), 3)], 1..=4),
        label: None,
        parsed_type: None,
    }, 0..=4);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_labelled_loop() {
    // loop: outer {}
    let tokens = vec![Token::Loop, Token::Colon, ident("outer"), Token::LeftCurly, Token::RightCurly, Token::Semicolon];

    let expected = loop_node(LoopExpr {
        initial: None,
        condition: None,
        increment: None,
        body: block(vec![], 3..=4),
        label: Some(sp("outer".to_string(), 2..=2)),
        parsed_type: None,
    }, 0..=4);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_while() {
    // while x < 10 {}
    let tokens = vec![
        Token::While, ident("x"), Token::Less, Token::IntLiteral(10), Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let expected = loop_node(LoopExpr {
        initial: None,
        condition: Some(boxed(binary(var("x", 1), Less, 2, int(10, 3)))),
        increment: None,
        body: block(vec![], 4..=5),
        label: None,
        parsed_type: None,
    }, 0..=5);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_labelled_while() {
    // while: outer x {}
    let tokens = vec![
        Token::While, Token::Colon, ident("outer"), ident("x"), Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let expected = loop_node(LoopExpr {
        initial: None,
        condition: Some(boxed(var("x", 3))),
        increment: None,
        body: block(vec![], 4..=5),
        label: Some(sp("outer".to_string(), 2..=2)),
        parsed_type: None,
    }, 0..=5);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_for() {
    // for (let int i = 0; i < 10; i = i + 1) {}
    let tokens = vec![
        Token::For, Token::LeftParen,
        Token::Let, Token::Int, ident("i"), Token::Assignment, Token::IntLiteral(0), Token::Semicolon,
        ident("i"), Token::Less, Token::IntLiteral(10), Token::Semicolon,
        ident("i"), Token::Assignment, ident("i"), Token::Plus, Token::IntLiteral(1),
        Token::RightParen,
        Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let initial = boxed(statement(sp(ASTNode::Declaration(node(DeclarationExpr {
        identifier: sp("i".to_string(), 4..=4),
        declaration_type: parsed_type(ParsedTypeEnum::Integer, 3),
        expr: Some(boxed(int(0, 6))),
        id: None,
    }, 2..=6)), 2..=6), 7));

    let increment = boxed(sp(ASTNode::Expr(sp(Expr::Assignment(node(AssignmentExpr {
        assignee: boxed(var_expr("i", 12)),
        expr: boxed(binary(var("i", 14), Plus, 15, int(1, 16))),
        parsed_type: None,
    }, 12..=16)), 12..=16)), 12..=16));

    let expected = loop_node(LoopExpr {
        initial: Some(initial),
        condition: Some(boxed(binary(var("i", 8), Less, 9, int(10, 10)))),
        increment: Some(increment),
        body: block(vec![], 18..=19),
        label: None,
        parsed_type: None,
    }, 0..=19);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_for_with_expression_increment() {
    // for (; x; x) {}
    let tokens = vec![
        Token::For, Token::LeftParen, Token::Semicolon, ident("x"), Token::Semicolon, ident("x"),
        Token::RightParen, Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let expected = loop_node(LoopExpr {
        initial: None,
        condition: Some(boxed(var("x", 3))),
        increment: Some(boxed(expr_node(var("x", 5)))),
        body: block(vec![], 7..=8),
        label: None,
        parsed_type: None,
    }, 0..=8);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_empty_for() {
    // for: outer (;;) {}
    let tokens = vec![
        Token::For, Token::Colon, ident("outer"),
        Token::LeftParen, Token::Semicolon, Token::Semicolon, Token::RightParen,
        Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];

    let expected = loop_node(LoopExpr {
        initial: None,
        condition: None,
        increment: None,
        body: block(vec![], 7..=8),
        label: Some(sp("outer".to_string(), 2..=2)),
        parsed_type: None,
    }, 0..=8);

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_for_missing_semicolon_fails() {
    // for (;) {}
    let tokens = vec![
        Token::For, Token::LeftParen, Token::Semicolon, Token::RightParen, Token::LeftCurly, Token::RightCurly,
        Token::Semicolon,
    ];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_while_without_condition_fails() {
    // while {}
    // `{}` is consumed as the condition (a block expression), leaving no body
    let tokens = vec![Token::While, Token::LeftCurly, Token::RightCurly, Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_loop_without_body_fails() {
    assert!(parse_node(vec![Token::Loop, Token::Semicolon]).is_err());
}
