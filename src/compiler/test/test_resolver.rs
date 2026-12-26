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

use std::collections::HashMap;

use super::FnType;
use super::Resolver;
use super::VarId;
use crate::ast::BlockExpr;
use crate::ast::Expr;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::Statement;
use crate::ast::test_utils::parse;
use crate::compiler::resolver::ResolvedType;
use crate::compiler::resolver::ResolvedTypeEnum;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// What the resolver found for one variable name in the source: the variable's id and declared type.
type Resolved = (VarId, ResolvedType);

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Resolves a program, and asserts that each name refers to the variable that its label says.
///
/// Every variable name in the source is written `name@label`, both where it is declared and where it is
/// used. The labels are removed before parsing, so `x@outer` and `x@inner` are both just `x` to the
/// resolver. Names with the same label must resolve to the same variable, and names with different labels
/// to different variables.
///
/// # Arguments
/// - `source`: the labelled source. Function names have no label.
///
/// # Panics
/// If `source` does not parse or resolve, a variable name has no label, or a label is wrong.
///
/// # Examples
/// ```ignore
/// assert_resolves("fn f(x@arg: int) -> int { let int x@local = x@arg; x@local; }");
/// ```
fn assert_resolves(source: &str) {
    let (unlabelled, labels) = split_labels(source);
    let mut program = parse(Program::parser(), &unlabelled).expect(source);
    Resolver::resolve(&mut program);

    let mut names = vec![];
    collect_program(&program, &mut names);
    assert_eq!(
        names.len(),
        labels.len(),
        "every variable needs a label: {source}"
    );

    // a variable's declaration comes before its uses, so the first name with a label declares it
    let mut declared: HashMap<&str, Resolved> = HashMap::new();
    for (label, (id, ty)) in labels.into_iter().zip(names) {
        if let Some(declaration) = declared.get(label) {
            assert_eq!(
                (id, ty),
                *declaration,
                "wrong variable for `@{label}`: {source}"
            );
        } else {
            assert!(
                declared
                    .values()
                    .all(|(other, _)| *other != id),
                "`@{label}` is not a new variable: {source}"
            );
            declared.insert(label, (id, ty));
        }
    }
}

/// Splits a labelled source into plain source and its labels.
///
/// # Arguments
/// - `source`: the source, with labels such as `x@outer`.
///
/// # Returns
/// The source without its labels, and the labels in source order, without the `@`.
fn split_labels(source: &str) -> (String, Vec<&str>) {
    let mut parts = source.split('@');
    let mut unlabelled = parts.next().unwrap().to_string();
    let mut labels = vec![];
    for part in parts {
        let end = part
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .unwrap_or(part.len());
        let (label, rest) = part.split_at(end);
        labels.push(label);
        unlabelled.push_str(rest);
    }
    (unlabelled, labels)
}

/// Collects what each variable name in a program resolved to, in source order.
///
/// # Arguments
/// - `program`: the resolved program.
/// - `names`: the list to append to.
///
/// # Panics
/// If a name was not resolved.
fn collect_program(program: &Program, names: &mut Vec<Resolved>) {
    for item in &program.items {
        match &item.inner {
            ProgramItem::Fn(fn_item) => {
                for (name, id, ty) in &fn_item.args {
                    names.push((id.expect(&name.inner), ty.inner.into()));
                }
                collect_block(&fn_item.body.inner, names);
            }
        }
    }
}

/// Collects what each variable name in a block resolved to, in source order.
///
/// # Arguments
/// - `block`: the resolved block.
/// - `names`: the list to append to.
///
/// # Panics
/// If a name was not resolved.
fn collect_block(block: &BlockExpr, names: &mut Vec<Resolved>) {
    for statement in &block.statements {
        match &statement.inner {
            Statement::Declaration(declaration) => {
                let declaration = &declaration.inner;
                names.push((
                    declaration
                        .id
                        .expect(&declaration.identifier.inner),
                    declaration
                        .declaration_type
                        .inner
                        .into(),
                ));
                if let Some(expr) = &declaration.expr {
                    collect_expr(expr, names);
                }
            }
            Statement::Result(result) => collect_expr(&result.expr, names),
            Statement::Expr(expr) => collect_expr(expr, names),
            Statement::Empty => {}
        }
    }
}

/// Collects what each variable name in an expression resolved to, in source order.
///
/// # Arguments
/// - `expr`: the resolved expression.
/// - `names`: the list to append to.
///
/// # Panics
/// If a name was not resolved, or its type is not an lvalue.
fn collect_expr(expr: &Expr, names: &mut Vec<Resolved>) {
    match expr {
        Expr::Assignment(assignment) => {
            collect_expr(&assignment.assignee, names);
            collect_expr(&assignment.expr, names);
        }
        Expr::Binary(binary) => {
            collect_expr(&binary.left, names);
            collect_expr(&binary.right, names);
        }
        Expr::Unary(unary) => collect_expr(&unary.expr, names),
        Expr::Primary(primary) => match &primary.inner {
            PrimaryExpr::Alloc(_) | PrimaryExpr::Literal(_) => {}
            PrimaryExpr::Call(call) => {
                for arg in &call.args {
                    collect_expr(arg, names);
                }
            }
            PrimaryExpr::Var(var) => {
                let name = &var.name.inner;
                let ty = var.ty.expect(name);
                assert!(ty.is_lvalue, "`{name}` is not an lvalue");
                names.push((var.id.expect(name), ty));
            }
            PrimaryExpr::Parens(expr) => collect_expr(&expr.inner, names),
            PrimaryExpr::Loop(loop_expr) => {
                if let Some(condition) = &loop_expr.condition {
                    collect_expr(condition, names);
                }
                collect_block(&loop_expr.body, names);
            }
            PrimaryExpr::If(if_expr) => {
                for branch in &if_expr.branches {
                    collect_expr(&branch.condition, names);
                    collect_block(&branch.body, names);
                }
                if let Some(otherwise) = &if_expr.otherwise {
                    collect_block(otherwise, names);
                }
            }
            PrimaryExpr::Block(block) => collect_block(&block.inner, names),
        },
    }
}

/// Resolves a program whose first function has a call as its first statement.
///
/// # Arguments
/// - `source`: the program's source, without labels.
///
/// # Returns
/// The function type that the call resolved to.
///
/// # Panics
/// If `source` does not parse or resolve, or does not start with a call.
///
/// # Examples
/// ```ignore
/// let ty = resolve_call("fn main() -> int { f(); } fn f() -> bool {}");
/// assert_eq!(ty.ret_ty, Boolean.into());
/// ```
fn resolve_call(source: &str) -> FnType {
    let mut program = parse(Program::parser(), source).expect(source);
    Resolver::resolve(&mut program);

    let ProgramItem::Fn(function) = &program.items[0].inner;
    if let Statement::Expr(expr) = &function.body.statements[0].inner
        && let Expr::Primary(primary) = &expr.inner
        && let PrimaryExpr::Call(call) = &primary.inner
    {
        return call.fn_ty.clone().expect(source);
    }
    panic!("does not start with a call: {source}");
}

/// Vars are resolved wherever an expression can hold them.
#[test]
fn test_every_position() {
    assert_resolves(
        "fn f(x@x: int, p@p: int*) -> int {
            let int y@y = x@x;
            result x@x;
            x@x = y@y;
            x@x + y@y;
            p@p[x@x];
            -x@x;
            *p@p;
            (x@x);
            f(x@x, p@p);
            { x@x; };
            loop { x@x; };
            while x@x { y@y; };
            if x@x { y@y; } else if x@x { y@y; } else { x@x; };
        }",
    );
}

/// Every variable is separate, whatever its type or function, even when the names are the same.
#[test]
fn test_separate_variables() {
    assert_resolves(
        "fn f(a@f_a: bool, b@f_b: int) -> int {
            let int* x@f_x;
            let char y@f_y;
            a@f_a; b@f_b; x@f_x; y@f_y;
        }
        fn g(a@g_a: int) -> int {
            let double x@g_x;
            a@g_a; x@g_x;
        }",
    );
}

/// An inner declaration hides the outer one until its block ends, but not in its own initializer.
#[test]
fn test_shadowing() {
    assert_resolves(
        "fn f() -> int {
            let int x@outer;
            {
                x@outer;
                let bool x@inner = x@outer;
                x@inner;
                { x@inner; };
            };
            x@outer;
        }",
    );
}

/// The body is a scope of its own, so it can declare an argument's name again.
#[test]
fn test_shadowed_argument() {
    assert_resolves(
        "fn f(x@arg: int) -> int {
            x@arg;
            let int x@local;
            x@local;
        }",
    );
}

/// Blocks next to each other can declare the same name.
#[test]
fn test_sibling_blocks() {
    assert_resolves(
        "fn f() -> int {
            { let int x@first; x@first; };
            { let int x@second; x@second; };
        }",
    );
}

#[test]
#[should_panic(expected = "`x` is already declared in this scope")]
fn test_duplicate_declaration() {
    assert_resolves("fn f() -> int { let int x@a; let int x@b; }");
}

#[test]
#[should_panic(expected = "argument `x` is declared twice")]
fn test_duplicate_argument() {
    assert_resolves("fn f(x@a: int, x@b: int) -> int {}");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_use_before_declaration() {
    assert_resolves("fn f() -> int { x@x; let int x@x; }");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_use_in_own_initializer() {
    assert_resolves("fn f() -> int { let int x@x = x@x; }");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_use_after_block() {
    assert_resolves("fn f() -> int { { let int x@x; }; x@x; }");
}

#[test]
#[should_panic(expected = "`x` is not declared")]
fn test_use_of_other_functions_argument() {
    assert_resolves("fn f(x@x: int) -> int {} fn g() -> int { x@x; }");
}

/// Wrong labels are caught, so the tests above can fail.
#[test]
#[should_panic(expected = "wrong variable for `@outer`")]
fn test_wrong_label() {
    assert_resolves("fn f() -> int { let int x@outer; { let int x@inner; x@outer; }; }");
}

/// A call gets the type of the function with its name, even if that function comes later.
#[test]
fn test_call() {
    let ty = resolve_call(
        "fn main() -> int { f('a', 1); }
         fn g(a: double) -> int {}
         fn f(a: char, b: int) -> bool {}",
    );
    assert_eq!(
        ty.arg_types,
        [
            ResolvedTypeEnum::Char.into(),
            ResolvedTypeEnum::Integer.into()
        ]
    );
    assert_eq!(ty.ret_ty, ResolvedTypeEnum::Boolean.into());
}

/// A function can call itself.
#[test]
fn test_recursive_call() {
    let ty = resolve_call("fn f(a: char) -> bool { f(a); }");
    assert_eq!(ty.arg_types, [ResolvedTypeEnum::Char.into()]);
    assert_eq!(ty.ret_ty, ResolvedTypeEnum::Boolean.into());
}

#[test]
#[should_panic(expected = "Attempted to call fn g that doesn't exist")]
fn test_undefined_call() {
    resolve_call("fn f() -> int { g(); }");
}

#[test]
#[should_panic(expected = "Function f is defined twice")]
fn test_duplicate_function() {
    assert_resolves("fn f() -> int {} fn f() -> int {}");
}

/// The built-in `putchar` counts as already defined.
#[test]
#[should_panic(expected = "Function putchar is defined twice")]
fn test_redefined_putchar() {
    assert_resolves("fn putchar(c@c: char) -> void {}");
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
