// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the type checker.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use logos::Logos;

use crate::ast::ASTNode;
use crate::ast::Expr;
use crate::ast::ParsedTypeEnum;
use crate::ast::ParsedTypeEnum::*;
use crate::ast::test_utils::parse_node;
use crate::ast::test_utils::sp;
use crate::compiler::resolver::Resolver;
use crate::compiler::type_checker::TypeChecker;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Lexes, parses, resolves and type checks `source`, a single block statement, returning the block's type.
fn check(source: &str) -> ParsedTypeEnum {
    let tokens = Token::lexer(source)
        .map(|token| token.expect("lex error"))
        .collect();
    let root = parse_node(tokens).expect("parse error");
    let mut root = vec![sp(root, 0..=0)];
    Resolver::resolve(&mut root);
    TypeChecker::check(&mut root);

    match &root[0].inner {
        ASTNode::Expr(expr) => match &expr.inner {
            Expr::Block(block) => block
                .inner
                .parsed_type
                .expect("block was not typed"),
            other => panic!("expected a block, found {other:?}"),
        },
        other => panic!("expected an expression, found {other:?}"),
    }
}

#[test]
fn test_block_without_result_is_void() {
    assert_eq!(check("{ let int x = 1; };"), Void);
}

#[test]
fn test_block_takes_type_of_its_results() {
    assert_eq!(check("{ result 1; };"), Integer);
    assert_eq!(check("{ result 1.5; };"), Double);
    assert_eq!(check("{ result 'a'; };"), Char);
    assert_eq!(check("{ result 1 < 2; };"), Boolean);
}

#[test]
fn test_var_and_arithmetic_types() {
    assert_eq!(
        check("{ let double d = 1.0; result d * 2.0 - d; };"),
        Double
    );
    assert_eq!(check("{ let int x = 1; result -(x % 3) << 1; };"), Integer);
}

#[test]
fn test_logic_yields_boolean() {
    assert_eq!(
        check("{ let int x = 1; result !(x == 1 and true) or x != 2; };"),
        Boolean
    );
}

#[test]
fn test_assignment_yields_assignee_type() {
    assert_eq!(check("{ let bool b; result b = true; };"), Boolean);
}

#[test]
fn test_if_takes_type_of_its_arms() {
    assert_eq!(
        check("{ result if true { result 1; } else if false { result 2; } else { result 3; }; };"),
        Integer
    );
    assert_eq!(
        check("{ let char c = if true { result 'a'; }; result c; };"),
        Char
    );
}

#[test]
fn test_loop_takes_type_of_its_results() {
    assert_eq!(check("{ result while true { result 1.0; }; };"), Double);
    assert_eq!(
        check("{ result for (let int i = 0; i < 3; i = i + 1) { if i == 2 { result! i; }; }; };"),
        Integer
    );
}

#[test]
fn test_result_depth_targets_outer_block() {
    // `result!` from the if arm exits the outer block, so the if itself is Void
    assert_eq!(check("{ if true { result! 7; }; result 8; };"), Integer);
    assert_eq!(check("{ { { result!! true; }; }; };"), Boolean);
}

#[test]
#[should_panic(expected = "the initializer of `x` must be Integer, found Boolean")]
fn test_initializer_type_mismatch_panics() {
    check("{ let int x = true; };");
}

#[test]
#[should_panic(expected = "the value assigned to `x` must be Double, found Integer")]
fn test_assignment_type_mismatch_panics() {
    check("{ let double x; x = 1; };");
}

#[test]
#[should_panic(
    expected = "both sides of Plus must have the same type: left is Integer, right is Double"
)]
fn test_mixed_operands_panic() {
    check("{ result 1 + 2.0; };");
}

#[test]
#[should_panic(expected = "And does not take Integer")]
fn test_logic_on_integers_panics() {
    check("{ result 1 and 2; };");
}

#[test]
#[should_panic(expected = "Not does not take Integer")]
fn test_logical_not_on_integer_panics() {
    check("{ result !1; };");
}

#[test]
#[should_panic(expected = "an if condition must be Boolean, found Integer")]
fn test_non_boolean_if_condition_panics() {
    check("{ if 1 { }; };");
}

#[test]
#[should_panic(expected = "a loop condition must be Boolean, found Integer")]
fn test_non_boolean_loop_condition_panics() {
    check("{ while 1 { }; };");
}

#[test]
#[should_panic(
    expected = "this result yields Boolean, but an earlier result for the same block yields Integer"
)]
fn test_disagreeing_results_panic() {
    check("{ result 1; result true; };");
}

#[test]
#[should_panic(
    expected = "this result yields Double, but an earlier result for the same block yields Integer"
)]
fn test_disagreeing_if_arms_panic() {
    check("{ result if true { result 1; } else { result 1.0; }; };");
}

#[test]
#[should_panic(expected = "a result must have a value, found Void")]
fn test_result_of_void_panics() {
    check("{ result { }; };");
}

#[test]
#[should_panic(expected = "result!! has no block to exit")]
fn test_result_too_deep_panics() {
    check("{ result!! 1; };");
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
