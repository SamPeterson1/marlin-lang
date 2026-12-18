use crate::ast::ASTNode;
use crate::ast::AssignmentExpr;
use crate::ast::DeclarationExpr;
use crate::ast::Expr;
use crate::ast::ParsedTypeEnum;
use crate::ast::ResultStatement;
use crate::ast::test_utils::block_expr;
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

#[test]
fn test_empty_block() {
    // {}
    let tokens = vec![Token::LeftCurly, Token::RightCurly, Token::Semicolon];
    assert_eq!(parse_node(tokens), Ok(expr_node(block_expr(vec![], 0..=1)).inner));
}

#[test]
fn test_block_statements() {
    // { let int x = 1; x = 2; result x; }
    let tokens = vec![
        Token::LeftCurly,
        Token::Let, Token::Int, ident("x"), Token::Assignment, Token::IntLiteral(1), Token::Semicolon,
        ident("x"), Token::Assignment, Token::IntLiteral(2), Token::Semicolon,
        Token::Result(0), ident("x"), Token::Semicolon,
        Token::RightCurly,
        Token::Semicolon,
    ];

    let declaration = statement(sp(ASTNode::Declaration(node(DeclarationExpr {
        identifier: sp("x".to_string(), 3..=3),
        declaration_type: parsed_type(ParsedTypeEnum::Integer, 2),
        expr: Some(boxed(int(1, 5))),
        id: None,
    }, 1..=5)), 1..=5), 6);

    let assignment = statement(sp(ASTNode::Expr(sp(Expr::Assignment(node(AssignmentExpr {
        assignee: boxed(var_expr("x", 7)),
        expr: boxed(int(2, 9)),
        parsed_type: None,
    }, 7..=9)), 7..=9)), 7..=9), 10);

    let result = statement(sp(ASTNode::Result(node(ResultStatement { depth: 0, expr: var("x", 12) }, 11..=12)), 11..=12), 13);

    let expected = expr_node(block_expr(vec![declaration, assignment, result], 0..=14));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_result_can_appear_anywhere() {
    // { result 1; x; }
    let tokens = vec![
        Token::LeftCurly,
        Token::Result(0), Token::IntLiteral(1), Token::Semicolon,
        ident("x"), Token::Semicolon,
        Token::RightCurly,
        Token::Semicolon,
    ];

    let result = statement(sp(ASTNode::Result(node(ResultStatement { depth: 0, expr: int(1, 2) }, 1..=2)), 1..=2), 3);
    let expected = expr_node(block_expr(vec![result, statement(expr_node(var("x", 4)), 5)], 0..=6));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_nested_block() {
    // { { x; }; }
    let tokens = vec![
        Token::LeftCurly,
        Token::LeftCurly, ident("x"), Token::Semicolon, Token::RightCurly, Token::Semicolon,
        Token::RightCurly,
        Token::Semicolon,
    ];

    let inner = statement(expr_node(block_expr(vec![statement(expr_node(var("x", 2)), 3)], 1..=4)), 5);
    let expected = expr_node(block_expr(vec![inner], 0..=6));

    assert_eq!(parse_node(tokens), Ok(expected.inner));
}

#[test]
fn test_missing_semicolon_fails() {
    // { x }
    let tokens = vec![Token::LeftCurly, ident("x"), Token::RightCurly, Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_block_like_statement_requires_semicolon() {
    // { {} }
    let tokens = vec![Token::LeftCurly, Token::LeftCurly, Token::RightCurly, Token::RightCurly, Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_unclosed_block_fails() {
    // { x;
    let tokens = vec![Token::LeftCurly, ident("x"), Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}
