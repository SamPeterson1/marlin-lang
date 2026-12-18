use crate::ast::ASTNode;
use crate::ast::AssignmentExpr;
use crate::ast::Expr;
use crate::ast::expr::BinaryOperator::Plus;
use crate::ast::test_utils::binary;
use crate::ast::test_utils::boxed;
use crate::ast::test_utils::expr_node;
use crate::ast::test_utils::ident;
use crate::ast::test_utils::int;
use crate::ast::test_utils::node;
use crate::ast::test_utils::parse_node;
use crate::ast::test_utils::sp;
use crate::ast::test_utils::var;
use crate::ast::test_utils::var_expr;
use crate::lexer::Token;

#[test]
fn test_assignment() {
    // x = 1
    let tokens = vec![ident("x"), Token::Assignment, Token::IntLiteral(1), Token::Semicolon];
    let expected = ASTNode::Expr(sp(Expr::Assignment(node(AssignmentExpr {
        assignee: boxed(var_expr("x", 0)),
        expr: boxed(int(1, 2)),
        parsed_type: None,
    }, 0..=2)), 0..=2));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_assignment_of_expression() {
    // x = x + 1
    let tokens = vec![ident("x"), Token::Assignment, ident("x"), Token::Plus, Token::IntLiteral(1), Token::Semicolon];
    let expected = ASTNode::Expr(sp(Expr::Assignment(node(AssignmentExpr {
        assignee: boxed(var_expr("x", 0)),
        expr: boxed(binary(var("x", 2), Plus, 3, int(1, 4))),
        parsed_type: None,
    }, 0..=4)), 0..=4));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_var_without_assignment_is_expression() {
    // x + 1  (starts like an assignment, falls back to an expression)
    let tokens = vec![ident("x"), Token::Plus, Token::IntLiteral(1), Token::Semicolon];
    let expected = expr_node(binary(var("x", 0), Plus, 1, int(1, 2))).inner;

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_non_var_assignee_fails() {
    // 1 = x
    let tokens = vec![Token::IntLiteral(1), Token::Assignment, ident("x"), Token::Semicolon];
    assert!(parse_node(tokens).is_err());
}

#[test]
fn test_chained_assignment_nests_right() {
    // x = y = 1  is  x = (y = 1)
    let tokens = vec![ident("x"), Token::Assignment, ident("y"), Token::Assignment, Token::IntLiteral(1), Token::Semicolon];
    let inner = sp(Expr::Assignment(node(AssignmentExpr {
        assignee: boxed(var_expr("y", 2)),
        expr: boxed(int(1, 4)),
        parsed_type: None,
    }, 2..=4)), 2..=4);
    let expected = ASTNode::Expr(sp(Expr::Assignment(node(AssignmentExpr {
        assignee: boxed(var_expr("x", 0)),
        expr: boxed(inner),
        parsed_type: None,
    }, 0..=4)), 0..=4));

    assert_eq!(parse_node(tokens), Ok(expected));
}

#[test]
fn test_assignment_missing_value_fails() {
    // x =
    assert!(parse_node(vec![ident("x"), Token::Assignment, Token::Semicolon]).is_err());
}
