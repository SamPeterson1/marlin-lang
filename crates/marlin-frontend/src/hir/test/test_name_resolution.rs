// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for how the HIR resolver links variables and calls to what they refer to.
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

use crate::ast;
use crate::ast::test_utils::parse;
use crate::compiler::CompilerContext;
use crate::compiler::types::Ty;
use crate::hir::BlockExpr;
use crate::hir::HirResolver;
use crate::hir::LValue;
use crate::hir::LValueKind;
use crate::hir::Program;
use crate::hir::ProgramItem;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::Statement;
use crate::hir::VarId;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// What the resolver found for one variable name in the source: the variable's id and declared type.
type Resolved = (VarId, Ty);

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
/// assert_resolves("fn f(x@arg: i64) -> i64 { let i64 x@local = x@arg; result x@local; }");
/// ```
fn assert_resolves(source: &str) {
    let (unlabelled, labels) = split_labels(source);
    let program = parse(ast::Program::parser(), &unlabelled).expect(source);
    let hir = HirResolver::resolve(program, CompilerContext::leak()).expect(source);

    let mut names = vec![];
    collect_program(&hir, &mut names);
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
fn collect_program(program: &Program, names: &mut Vec<Resolved>) {
    for item in &program.items {
        match &item.inner {
            ProgramItem::Fn(fn_item) => {
                for (_, ty, id) in &fn_item.args {
                    names.push((*id, ty.inner));
                }
                collect_block(&fn_item.body, names);
            }
        }
    }
}

/// Collects what each variable name in a block resolved to, in source order.
///
/// # Arguments
/// - `block`: the resolved block.
/// - `names`: the list to append to.
fn collect_block(block: &BlockExpr, names: &mut Vec<Resolved>) {
    for statement in &block.statements {
        match &statement.inner {
            Statement::Declaration(declaration) => {
                names.push((declaration.id, declaration.declaration_type.inner));
                if let Some(expr) = &declaration.expr {
                    collect_rvalue(expr, names);
                }
            }
            Statement::Expr(expr) => collect_rvalue(expr, names),
        }
    }
    if let Some(result) = &block.result {
        collect_rvalue(&result.expr, names);
    }
}

/// Collects what each variable name in an lvalue resolved to, in source order.
///
/// # Arguments
/// - `lvalue`: the resolved lvalue.
/// - `names`: the list to append to.
fn collect_lvalue(lvalue: &LValue, names: &mut Vec<Resolved>) {
    match &lvalue.kind {
        LValueKind::Var(var) => names.push((var.id, lvalue.ty)),
        LValueKind::Deref(pointer) => collect_rvalue(pointer, names),
        LValueKind::Index(index) => {
            collect_lvalue(&index.base, names);
            collect_rvalue(&index.index, names);
        }
        LValueKind::Field(field) => collect_lvalue(&field.expr, names),
        LValueKind::Assign(assignment) => {
            collect_lvalue(&assignment.assignee, names);
            collect_rvalue(&assignment.expr, names);
        }
    }
}

/// Collects what each variable name in an rvalue resolved to, in source order.
///
/// # Arguments
/// - `rvalue`: the resolved rvalue.
/// - `names`: the list to append to.
fn collect_rvalue(rvalue: &RValue, names: &mut Vec<Resolved>) {
    match &rvalue.kind {
        RValueKind::Load(lvalue) | RValueKind::AddressOf(lvalue) => collect_lvalue(lvalue, names),
        RValueKind::Literal(_) => {}
        RValueKind::Binary(binary) => {
            collect_rvalue(&binary.left, names);
            collect_rvalue(&binary.right, names);
        }
        RValueKind::Unary(unary) => collect_rvalue(&unary.expr, names),
        RValueKind::Cast(cast) => collect_rvalue(&cast.expr, names),
        RValueKind::Call(call) => {
            for arg in &call.args {
                collect_rvalue(arg, names);
            }
        }
        RValueKind::Block(block) => collect_block(block, names),
        RValueKind::If(if_expr) => {
            for branch in &if_expr.branches {
                collect_rvalue(&branch.condition, names);
                collect_block(&branch.body, names);
            }
            if let Some(otherwise) = &if_expr.otherwise {
                collect_block(otherwise, names);
            }
        }
        RValueKind::Loop(loop_expr) => {
            if let Some(condition) = &loop_expr.condition {
                collect_rvalue(condition, names);
            }
            collect_block(&loop_expr.body, names);
            if let Some(otherwise) = &loop_expr.otherwise {
                collect_block(otherwise, names);
            }
        }
    }
}

/// Vars are resolved wherever an expression can hold them.
#[test]
fn test_every_position() {
    assert_resolves(
        "fn f(x@x: i64, p@p: *i64, a@a: [3]i64, b@b: bool) -> i64 {
            let i64 y@y = x@x;
            x@x = y@y;
            x@x + y@y;
            a@a[x@x];
            &a@a as *[]i64;
            -x@x;
            *p@p;
            (x@x);
            f(x@x, p@p, a@a, b@b);
            { x@x; };
            { result x@x; } = y@y;
            loop { x@x; };
            while b@b { y@y; };
            while b@b { y@y; } else { x@x; };
            if b@b { y@y; } else if b@b { y@y; } else { x@x; };
            result x@x;
        }",
    );
}

/// Every variable is separate, whatever its type or function, even when the names are the same.
#[test]
fn test_separate_variables() {
    assert_resolves(
        "fn f(a@f_a: bool, b@f_b: i64) -> void {
            let *i64 x@f_x;
            let u8 y@f_y;
            a@f_a; b@f_b; x@f_x; y@f_y;
        }
        fn g(a@g_a: i64) -> void {
            let f64 x@g_x;
            a@g_a; x@g_x;
        }",
    );
}

/// An inner declaration hides the outer one until its block ends, but not in its own initializer.
#[test]
fn test_shadowing() {
    assert_resolves(
        "fn f() -> void {
            let i64 x@outer;
            {
                x@outer;
                let i64 x@inner = x@outer;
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
        "fn f(x@arg: i64) -> void {
            x@arg;
            let i64 x@local;
            x@local;
        }",
    );
}

/// Blocks next to each other can declare the same name.
#[test]
fn test_sibling_blocks() {
    assert_resolves(
        "fn f() -> void {
            { let i64 x@first; x@first; };
            { let i64 x@second; x@second; };
        }",
    );
}

/// The `else` of a `while` is a scope of its own, so it does not see what the body declares.
#[test]
fn test_while_else_scope() {
    assert_resolves(
        "fn f(x@arg: bool) -> void {
            while x@arg { let i64 x@body; x@body; } else { x@arg; let i64 x@else; x@else; };
            x@arg;
        }",
    );
}

#[test]
#[should_panic(expected = "`x` is already declared in this scope")]
fn test_duplicate_declaration() {
    assert_resolves("fn f() -> i64 { let i64 x@a; let i64 x@b; }");
}

#[test]
#[should_panic(expected = "argument `x` is declared twice")]
fn test_duplicate_argument() {
    assert_resolves("fn f(x@a: i64, x@b: i64) -> i64 {}");
}

#[test]
#[should_panic(expected = "cannot find variable x")]
fn test_use_before_declaration() {
    assert_resolves("fn f() -> i64 { x@x; let i64 x@x; }");
}

#[test]
#[should_panic(expected = "cannot find variable x")]
fn test_use_in_own_initializer() {
    assert_resolves("fn f() -> i64 { let i64 x@x = x@x; }");
}

#[test]
#[should_panic(expected = "cannot find variable x")]
fn test_use_after_block() {
    assert_resolves("fn f() -> i64 { { let i64 x@x; }; x@x; }");
}

#[test]
#[should_panic(expected = "cannot find variable x")]
fn test_use_of_other_functions_argument() {
    assert_resolves("fn f(x@x: i64) -> void {} fn g() -> i64 { x@x; }");
}

/// Wrong labels are caught, so the tests above can fail.
#[test]
#[should_panic(expected = "wrong variable for `@outer`")]
fn test_wrong_label() {
    assert_resolves("fn f() -> void { let i64 x@outer; { let i64 x@inner; x@outer; }; }");
}

/// A call finds the function with its name, even if that function comes later.
#[test]
fn test_call() {
    assert_resolves(
        "fn main() -> void { let bool x@x = f('a', 1i64); }
         fn g(a@g_a: f64) -> i64 { result 1i64; }
         fn f(a@f_a: u8, b@f_b: i64) -> bool { result true; }",
    );
}

/// A function can call itself.
#[test]
fn test_recursive_call() {
    assert_resolves("fn f(a@a: u8) -> bool { result f(a@a); }");
}

#[test]
#[should_panic(expected = "Attempted to call fn g that doesn't exist")]
fn test_undefined_call() {
    assert_resolves("fn f() -> i64 { g(); }");
}

#[test]
#[should_panic(expected = "Function f is defined twice")]
fn test_duplicate_function() {
    assert_resolves("fn f() -> i64 {} fn f() -> i64 {}");
}

#[test]
#[should_panic(expected = "Struct S is defined twice")]
fn test_duplicate_struct() {
    assert_resolves("struct S { a: i64 } struct S { b: i64 }");
}

/// The built-in `putchar` counts as already defined.
#[test]
#[should_panic(expected = "Function putchar is defined twice")]
fn test_redefined_putchar() {
    assert_resolves("fn putchar(c@c: u8) -> void {}");
}

/// The built-in `getchar` counts as already defined.
#[test]
#[should_panic(expected = "Function getchar is defined twice")]
fn test_redefined_getchar() {
    assert_resolves("fn getchar() -> i64 {}");
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
