use crate::{
    ast::{
        ASTNode, ResultStatement,
        expr::BinaryOperator::Times,
        test_utils::{node, binary, ident, int, parse_node, sp, var},
    },
    lexer::Token,
};

#[test]
fn test_result() {
    // result x
    let tokens = vec![Token::Result(0), ident("x"), Token::Semicolon];
    let expected = ASTNode::Result(node(ResultStatement { depth: 0, expr: var("x", 1) }, 0..=1));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_result_of_expression() {
    // result x * 2
    let tokens = vec![Token::Result(0), ident("x"), Token::Star, Token::IntLiteral(2), Token::Semicolon];
    let expected = ASTNode::Result(node(ResultStatement { depth: 0, expr: binary(var("x", 1), Times, 2, int(2, 3)) }, 0..=3));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_result_without_expression_fails() {
    assert!(parse_node(vec![Token::Result(0), Token::Semicolon]).is_err());
}
