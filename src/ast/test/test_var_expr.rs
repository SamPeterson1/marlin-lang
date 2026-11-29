use chumsky::Parser;

use crate::{ast::{VarExpr, test_utils::{ident, input, var_expr}}, compiler::visit::Parsed, lexer::Token};

fn parse(tokens: Vec<Token>) -> Option<VarExpr<Parsed>> {
    let (input, _) = input(tokens.into_iter());
    VarExpr::parser().parse(input).into_output()
}

#[test]
fn test_var() {
    assert_eq!(parse(vec![ident("foo")]), Some(var_expr("foo", 0).inner));
}

#[test]
fn test_keyword_is_not_var() {
    assert_eq!(parse(vec![Token::Let]), None);
}

#[test]
fn test_literal_is_not_var() {
    assert_eq!(parse(vec![Token::IntLiteral(1)]), None);
}
