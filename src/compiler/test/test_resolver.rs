use logos::Logos;

use crate::{
    ast::{ASTNode, DeclarationExpr, Expr, PrimaryExpr, VarId, test_utils::{parse_node, span_of}},
    compiler::{resolver::Resolver, visit::Resolved},
    lexer::Token,
};

/// Lexes, parses and resolves `source`, returning every declaration and var as `(name, id)` in source order.
fn resolve(source: &str) -> Vec<(String, u32)> {
    let tokens = Token::lexer(source).map(|token| token.expect("lex error")).collect();
    let root = parse_node(tokens).expect("parse error");
    let resolved = Resolver::resolve(root, span_of(0..=0));

    let mut names = Vec::new();
    collect_node(&resolved, &mut names);
    names.into_iter().map(|(name, VarId(id))| (name, id)).collect()
}

fn ids(expected: &[(&str, u32)]) -> Vec<(String, u32)> {
    expected.iter().map(|&(name, id)| (name.to_string(), id)).collect()
}

fn collect_node(node: &ASTNode<Resolved>, out: &mut Vec<(String, VarId)>) {
    match node {
        ASTNode::Assignment(assignment) => {
            collect_node(&assignment.assignee.inner, out);
            collect_node(&assignment.expr.inner, out);
        }
        ASTNode::Declaration(declaration) => collect_declaration(&declaration.inner, out),
        ASTNode::Result(result) => collect_expr(&result.expr.inner, out),
        ASTNode::Expr(expr) => collect_expr(&expr.inner, out),
    }
}

fn collect_declaration(declaration: &DeclarationExpr<Resolved>, out: &mut Vec<(String, VarId)>) {
    if let Some(expr) = &declaration.expr {
        collect_node(&expr.inner, out);
    }
    out.push((declaration.identifier.inner.clone(), declaration.id()));
}

fn collect_expr(expr: &Expr<Resolved>, out: &mut Vec<(String, VarId)>) {
    match expr {
        Expr::Binary(binary) => {
            collect_expr(&binary.left.inner, out);
            collect_expr(&binary.right.inner, out);
        }
        Expr::Unary(unary) => collect_expr(&unary.expr.inner, out),
        Expr::Primary(primary) => match &primary.inner {
            PrimaryExpr::Literal(_) => {}
            PrimaryExpr::Var(var) => out.push((var.name.inner.clone(), var.id())),
            PrimaryExpr::Parens(expr) => collect_expr(&expr.inner, out),
            PrimaryExpr::Loop(loop_expr) => {
                if let Some(initial) = &loop_expr.initial {
                    collect_declaration(&initial.inner, out);
                }
                if let Some(condition) = &loop_expr.condition {
                    collect_node(&condition.inner, out);
                }
                if let Some(increment) = &loop_expr.increment {
                    collect_node(&increment.inner, out);
                }
                for statement in &loop_expr.body.statements {
                    collect_node(&statement.inner, out);
                }
            }
            PrimaryExpr::If(if_expr) => {
                collect_node(&if_expr.condition.inner, out);
                collect_node(&if_expr.success.inner, out);
                if let Some(fail) = &if_expr.fail {
                    collect_node(&fail.inner, out);
                }
            }
            PrimaryExpr::Block(block) => {
                for statement in &block.statements {
                    collect_node(&statement.inner, out);
                }
            }
        },
    }
}

#[test]
fn test_var_resolves_to_declaration() {
    assert_eq!(resolve("{ let int x = 1; x; }"), ids(&[("x", 0), ("x", 0)]));
}

#[test]
fn test_resolves_through_enclosing_scopes() {
    assert_eq!(resolve("{ let int x = 1; { { x; }; }; }"), ids(&[("x", 0), ("x", 0)]));
}

#[test]
fn test_inner_declaration_shadows_outer() {
    assert_eq!(
        resolve("{ let int x = 1; { let int x = 2; x; }; x; }"),
        ids(&[("x", 0), ("x", 1), ("x", 1), ("x", 0)]),
    );
}

#[test]
fn test_initializer_reads_outer_declaration() {
    assert_eq!(
        resolve("{ let int x = 1; { let int x = x + 1; }; }"),
        ids(&[("x", 0), ("x", 0), ("x", 1)]),
    );
}

#[test]
fn test_use_before_shadowing_declaration_reads_outer() {
    assert_eq!(
        resolve("{ let int x; { x; let int x; x; }; }"),
        ids(&[("x", 0), ("x", 0), ("x", 1), ("x", 1)]),
    );
}

#[test]
fn test_sibling_scopes_can_reuse_names() {
    assert_eq!(
        resolve("{ { let int x; x; }; { let int x; x; }; }"),
        ids(&[("x", 0), ("x", 0), ("x", 1), ("x", 1)]),
    );
}

#[test]
fn test_distinct_names_get_distinct_ids() {
    assert_eq!(
        resolve("{ let int x; let int y = x; y = x + y; }"),
        ids(&[("x", 0), ("x", 0), ("y", 1), ("y", 1), ("x", 0), ("y", 1)]),
    );
}

#[test]
fn test_for_initializer_is_visible_in_loop() {
    assert_eq!(
        resolve("{ for (let int i = 0; i < 10; i = i + 1) { i; }; }"),
        ids(&[("i", 0), ("i", 0), ("i", 0), ("i", 0), ("i", 0)]),
    );
}

#[test]
fn test_loop_body_can_shadow_initializer() {
    assert_eq!(
        resolve("{ for (let int i = 0; ;) { let int i; i; }; }"),
        ids(&[("i", 0), ("i", 1), ("i", 1)]),
    );
}

#[test]
fn test_if_branches_are_scoped() {
    assert_eq!(
        resolve("{ let int x; if x { let int x; x; } else { x; }; }"),
        ids(&[("x", 0), ("x", 0), ("x", 1), ("x", 1), ("x", 0)]),
    );
}

#[test]
#[should_panic(expected = "`x` is already declared in this scope")]
fn test_redeclaration_in_same_scope_panics() {
    resolve("{ let int x; let int x; }");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_undeclared_var_panics() {
    resolve("{ x; }");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_declaration_is_not_visible_after_its_block() {
    resolve("{ { let int x; }; x; }");
}

#[test]
#[should_panic(expected = "`i` is not declared")]
fn test_for_initializer_is_not_visible_after_loop() {
    resolve("{ for (let int i = 0; ;) {}; i; }");
}
