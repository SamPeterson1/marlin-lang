use crate::ast::ASTNode;
use crate::ast::DeclarationExpr;
use crate::ast::ParsedTypeEnum;
use crate::ast::expr::BinaryOperator::Plus;
use crate::ast::test_utils::binary;
use crate::ast::test_utils::boxed;
use crate::ast::test_utils::ident;
use crate::ast::test_utils::int;
use crate::ast::test_utils::node;
use crate::ast::test_utils::parse_node;
use crate::ast::test_utils::parsed_type;
use crate::ast::test_utils::sp;
use crate::ast::test_utils::var;
use crate::lexer::Token;

#[test]
fn test_declaration_with_value() {
    // let int x = 5
    let tokens = vec![Token::Let, Token::Int, ident("x"), Token::Assignment, Token::IntLiteral(5), Token::Semicolon];
    let expected = ASTNode::Declaration(node(DeclarationExpr {
        identifier: sp("x".to_string(), 2..=2),
        declaration_type: parsed_type(ParsedTypeEnum::Integer, 1),
        expr: Some(boxed(int(5, 4))),
        id: None,
    }, 0..=4));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_declaration_without_value() {
    // let bool flag
    let tokens = vec![Token::Let, Token::Bool, ident("flag"), Token::Semicolon];
    let expected = ASTNode::Declaration(node(DeclarationExpr {
        identifier: sp("flag".to_string(), 2..=2),
        declaration_type: parsed_type(ParsedTypeEnum::Boolean, 1),
        expr: None,
        id: None,
    }, 0..=2));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_declaration_with_expression_value() {
    // let int y = x + 1
    let tokens = vec![
        Token::Let, Token::Int, ident("y"), Token::Assignment, ident("x"), Token::Plus, Token::IntLiteral(1),
        Token::Semicolon,
    ];
    let expected = ASTNode::Declaration(node(DeclarationExpr {
        identifier: sp("y".to_string(), 2..=2),
        declaration_type: parsed_type(ParsedTypeEnum::Integer, 1),
        expr: Some(boxed(binary(var("x", 4), Plus, 5, int(1, 6)))),
        id: None,
    }, 0..=6));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_declaration_without_type_fails() {
    // let x = 5
    let tokens = vec![Token::Let, ident("x"), Token::Assignment, Token::IntLiteral(5), Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_declaration_without_identifier_fails() {
    // let int = 5
    let tokens = vec![Token::Let, Token::Int, Token::Assignment, Token::IntLiteral(5), Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_declaration_missing_value_fails() {
    // let int x =
    let tokens = vec![Token::Let, Token::Int, ident("x"), Token::Assignment, Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}
