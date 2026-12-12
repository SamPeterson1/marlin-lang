use crate::{
    ast::test_utils::{expr_node, ident, parse_node, var},
    lexer::Token,
};

#[test]
fn test_bare_expression() {
    assert_eq!(parse_node(vec![ident("x"), Token::Semicolon]), Ok(expr_node(var("x", 0)).inner));
}

#[test]
fn test_statement_requires_semicolon() {
    assert!(parse_node(vec![ident("x")]).is_err());
}

#[test]
fn test_empty_input_fails() {
    assert!(parse_node(vec![]).is_err());
}

#[test]
fn test_trailing_tokens_fail() {
    assert!(parse_node(vec![ident("x"), ident("y"), Token::Semicolon]).is_err());
}
