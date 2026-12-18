// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the resolver.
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
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::MathExpr;
use crate::ast::PrimaryExpr;
use crate::ast::VarId;
use crate::ast::test_utils::parse_node;
use crate::ast::test_utils::sp;
use crate::compiler::resolver::Resolver;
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

/// Lexes, parses and resolves `source`, returning every declaration and var as `(name, id)` in source order.
fn resolve(source: &str) -> Vec<(String, u32)> {
    let tokens = Token::lexer(source)
        .map(|token| token.expect("lex error"))
        .collect();
    let root = parse_node(tokens).expect("parse error");
    let mut resolved = vec![sp(root, 0..=0)];
    Resolver::resolve(&mut resolved);

    let mut names = Vec::new();
    resolved
        .iter()
        .for_each(|node| collect_node(&node.inner, &mut names));
    names
        .into_iter()
        .map(|(name, VarId(id))| (name, id))
        .collect()
}

fn ids(expected: &[(&str, u32)]) -> Vec<(String, u32)> {
    expected
        .iter()
        .map(|&(name, id)| (name.to_string(), id))
        .collect()
}

fn collect_node(node: &ASTNode, out: &mut Vec<(String, VarId)>) {
    match node {
        ASTNode::Declaration(declaration) => collect_declaration(&declaration.inner, out),
        ASTNode::Result(result) => collect_expr(&result.expr.inner, out),
        ASTNode::Expr(expr) => collect_expr(&expr.inner, out),
    }
}

fn collect_declaration(declaration: &DeclarationStatement, out: &mut Vec<(String, VarId)>) {
    if let Some(expr) = &declaration.expr {
        collect_expr(&expr.inner, out);
    }
    out.push((
        declaration.identifier.inner.clone(),
        declaration.id.unwrap(),
    ));
}

fn collect_expr(expr: &Expr, out: &mut Vec<(String, VarId)>) {
    match expr {
        Expr::Assignment(assignment) => {
            let assignee = &assignment.assignee.inner;
            out.push((assignee.name.inner.clone(), assignee.id.unwrap()));
            collect_expr(&assignment.expr.inner, out);
        }
        Expr::Loop(loop_expr) => {
            if let Some(initial) = &loop_expr.initial {
                collect_node(&initial.inner, out);
            }
            if let Some(condition) = &loop_expr.condition {
                collect_expr(&condition.inner, out);
            }
            if let Some(increment) = &loop_expr.increment {
                collect_node(&increment.inner, out);
            }
            for statement in &loop_expr.body.statements {
                collect_node(&statement.inner, out);
            }
        }
        Expr::If(if_expr) => {
            for branch in &if_expr.branches {
                collect_expr(&branch.condition.inner, out);
                for statement in &branch.body.statements {
                    collect_node(&statement.inner, out);
                }
            }
            if let Some(otherwise) = &if_expr.otherwise {
                for statement in &otherwise.statements {
                    collect_node(&statement.inner, out);
                }
            }
        }
        Expr::Block(block) => {
            for statement in &block.statements {
                collect_node(&statement.inner, out);
            }
        }
        Expr::Math(math) => collect_math(&math.inner, out),
    }
}

fn collect_math(math: &MathExpr, out: &mut Vec<(String, VarId)>) {
    match math {
        MathExpr::Binary(binary) => {
            collect_math(&binary.left.inner, out);
            collect_math(&binary.right.inner, out);
        }
        MathExpr::Unary(unary) => collect_math(&unary.expr.inner, out),
        MathExpr::Primary(primary) => match &primary.inner {
            PrimaryExpr::Literal(_) => {}
            PrimaryExpr::Var(var) => out.push((var.name.inner.clone(), var.id.unwrap())),
            PrimaryExpr::Parens(expr) => collect_expr(&expr.inner, out),
        },
    }
}

#[test]
fn test_var_resolves_to_declaration() {
    assert_eq!(
        resolve("{ let int x = 1; x; };"),
        ids(&[("x", 0), ("x", 0)])
    );
}

#[test]
fn test_resolves_through_enclosing_scopes() {
    assert_eq!(
        resolve("{ let int x = 1; { { x; }; }; };"),
        ids(&[("x", 0), ("x", 0)])
    );
}

#[test]
fn test_inner_declaration_shadows_outer() {
    assert_eq!(
        resolve("{ let int x = 1; { let int x = 2; x; }; x; };"),
        ids(&[("x", 0), ("x", 1), ("x", 1), ("x", 0)]),
    );
}

#[test]
fn test_initializer_reads_outer_declaration() {
    assert_eq!(
        resolve("{ let int x = 1; { let int x = x + 1; }; };"),
        ids(&[("x", 0), ("x", 0), ("x", 1)]),
    );
}

#[test]
fn test_use_before_shadowing_declaration_reads_outer() {
    assert_eq!(
        resolve("{ let int x; { x; let int x; x; }; };"),
        ids(&[("x", 0), ("x", 0), ("x", 1), ("x", 1)]),
    );
}

#[test]
fn test_sibling_scopes_can_reuse_names() {
    assert_eq!(
        resolve("{ { let int x; x; }; { let int x; x; }; };"),
        ids(&[("x", 0), ("x", 0), ("x", 1), ("x", 1)]),
    );
}

#[test]
fn test_distinct_names_get_distinct_ids() {
    assert_eq!(
        resolve("{ let int x; let int y = x; y = x + y; };"),
        ids(&[("x", 0), ("x", 0), ("y", 1), ("y", 1), ("x", 0), ("y", 1)]),
    );
}

#[test]
fn test_for_initializer_is_visible_in_loop() {
    assert_eq!(
        resolve("{ for (let int i = 0; i < 10; i = i + 1) { i; }; };"),
        ids(&[("i", 0), ("i", 0), ("i", 0), ("i", 0), ("i", 0)]),
    );
}

#[test]
fn test_loop_body_can_shadow_initializer() {
    assert_eq!(
        resolve("{ for (let int i = 0; ;) { let int i; i; }; };"),
        ids(&[("i", 0), ("i", 1), ("i", 1)]),
    );
}

#[test]
fn test_if_branches_are_scoped() {
    assert_eq!(
        resolve("{ let int x; if x { let int x; x; } else { x; }; };"),
        ids(&[("x", 0), ("x", 0), ("x", 1), ("x", 1), ("x", 0)]),
    );
}

#[test]
#[should_panic(expected = "`x` is already declared in this scope")]
fn test_redeclaration_in_same_scope_panics() {
    resolve("{ let int x; let int x; };");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_undeclared_var_panics() {
    resolve("{ x; };");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_declaration_is_not_visible_after_its_block() {
    resolve("{ { let int x; }; x; };");
}

#[test]
#[should_panic(expected = "`i` is not declared")]
fn test_for_initializer_is_not_visible_after_loop() {
    resolve("{ for (let int i = 0; ;) {}; i; };");
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
