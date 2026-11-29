use crate::{
    ast::{
        ASTNode, RawAssignmentExpr,
        expr::BinaryOperator::Plus,
        test_utils::{node, binary, boxed, expr_node, ident, int, parse_node, sp, var},
    },
    lexer::Token,
};

#[test]
fn test_assignment() {
    // x = 1
    let tokens = vec![ident("x"), Token::Assignment, Token::IntLiteral(1)];
    let expected = ASTNode::Assignment(node(RawAssignmentExpr {
        assignee: boxed(expr_node(var("x", 0))),
        expr: boxed(expr_node(int(1, 2))),
    }, 0..=2));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_assignment_of_expression() {
    // x = x + 1
    let tokens = vec![ident("x"), Token::Assignment, ident("x"), Token::Plus, Token::IntLiteral(1)];
    let expected = ASTNode::Assignment(node(RawAssignmentExpr {
        assignee: boxed(expr_node(var("x", 0))),
        expr: boxed(expr_node(binary(var("x", 2), Plus, 3, int(1, 4)))),
    }, 0..=4));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_var_without_assignment_is_expression() {
    // x + 1  (starts like an assignment, falls back to an expression)
    let tokens = vec![ident("x"), Token::Plus, Token::IntLiteral(1)];
    let expected = expr_node(binary(var("x", 0), Plus, 1, int(1, 2))).inner;

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_non_var_assignee_fails() {
    // 1 = x
    let tokens = vec![Token::IntLiteral(1), Token::Assignment, ident("x")];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_chained_assignment_fails() {
    // x = y = 1
    let tokens = vec![ident("x"), Token::Assignment, ident("y"), Token::Assignment, Token::IntLiteral(1)];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_assignment_missing_value_fails() {
    // x =
    assert!(parse_node(vec![ident("x"), Token::Assignment]).is_err());
}
