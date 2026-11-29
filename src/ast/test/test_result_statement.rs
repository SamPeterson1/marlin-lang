use crate::{
    ast::{
        ASTNode, RawResultStatement,
        expr::BinaryOperator::Times,
        test_utils::{node, binary, ident, int, parse_node, sp, var},
    },
    lexer::Token,
};

#[test]
fn test_result() {
    // result x
    let tokens = vec![Token::Result, ident("x")];
    let expected = ASTNode::Result(node(RawResultStatement { expr: var("x", 1) }, 0..=1));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_result_of_expression() {
    // result x * 2
    let tokens = vec![Token::Result, ident("x"), Token::Star, Token::IntLiteral(2)];
    let expected = ASTNode::Result(node(RawResultStatement { expr: binary(var("x", 1), Times, 2, int(2, 3)) }, 0..=3));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_result_without_expression_fails() {
    assert!(parse_node(vec![Token::Result]).is_err());
}
