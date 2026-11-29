use crate::{
    ast::{
        ASTNode, RawAssignmentExpr, RawDeclarationExpr, ParsedTypeEnum, RawResultStatement,
        test_utils::{node, block_expr, boxed, expr_node, ident, int, parse_node, parsed_type, sp, var},
    },
    lexer::Token,
};

#[test]
fn test_empty_block() {
    // {}
    let tokens = vec![Token::LeftCurly, Token::RightCurly];
    assert_eq!(parse_node(tokens), Ok(expr_node(block_expr(vec![], 0..=1)).inner));
}

#[test]
fn test_block_statements() {
    // { let int x = 1; x = 2; result x; }
    let tokens = vec![
        Token::LeftCurly,
        Token::Let, Token::Int, ident("x"), Token::Assignment, Token::IntLiteral(1), Token::Semicolon,
        ident("x"), Token::Assignment, Token::IntLiteral(2), Token::Semicolon,
        Token::Result, ident("x"), Token::Semicolon,
        Token::RightCurly,
    ];

    let declaration = sp(ASTNode::Declaration(node(RawDeclarationExpr {
        identifier: sp("x".to_string(), 3..=3),
        declaration_type: parsed_type(ParsedTypeEnum::Integer, 2),
        expr: Some(boxed(expr_node(int(1, 5)))),
        id: None,
    }, 1..=5)), 1..=5);

    let assignment = sp(ASTNode::Assignment(node(RawAssignmentExpr {
        assignee: boxed(expr_node(var("x", 7))),
        expr: boxed(expr_node(int(2, 9))),
    }, 7..=9)), 7..=9);

    let result = sp(ASTNode::Result(node(RawResultStatement { expr: var("x", 12) }, 11..=12)), 11..=12);

    let expected = expr_node(block_expr(vec![declaration, assignment, result], 0..=14));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_result_can_appear_anywhere() {
    // { result 1; x; }
    let tokens = vec![
        Token::LeftCurly,
        Token::Result, Token::IntLiteral(1), Token::Semicolon,
        ident("x"), Token::Semicolon,
        Token::RightCurly,
    ];

    let result = sp(ASTNode::Result(node(RawResultStatement { expr: int(1, 2) }, 1..=2)), 1..=2);
    let expected = expr_node(block_expr(vec![result, expr_node(var("x", 4))], 0..=6));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_nested_block() {
    // { { x; }; }
    let tokens = vec![
        Token::LeftCurly,
        Token::LeftCurly, ident("x"), Token::Semicolon, Token::RightCurly, Token::Semicolon,
        Token::RightCurly,
    ];

    let inner = expr_node(block_expr(vec![expr_node(var("x", 2))], 1..=4));
    let expected = expr_node(block_expr(vec![inner], 0..=6));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_missing_semicolon_fails() {
    // { x }
    let tokens = vec![Token::LeftCurly, ident("x"), Token::RightCurly];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_block_like_statement_requires_semicolon() {
    // { {} }
    let tokens = vec![Token::LeftCurly, Token::LeftCurly, Token::RightCurly, Token::RightCurly];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_unclosed_block_fails() {
    // { x;
    let tokens = vec![Token::LeftCurly, ident("x"), Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}
