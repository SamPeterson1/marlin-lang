// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the types that the HIR resolver gives expressions, and its type errors.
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

use crate::ast::ParsedType;
use crate::ast::Program;
use crate::ast::test_utils::parse;
use crate::compiler::CompilerContext;
use crate::hir::HirResolver;
use crate::hir::LValueKind;
use crate::hir::ProgramItem;
use crate::hir::RValueKind;
use crate::hir::Statement;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// A variable of each type, and the name of its type. `in_function` declares them.
const VARS: [(&str, &str); 8] = [
    ("i", "i64"),
    ("c", "u8"),
    ("d", "f64"),
    ("e", "f32"),
    ("b", "bool"),
    ("p", "*i64"),
    ("a", "[3]i64"),
    ("s", "*[]i64"),
];

/// Wraps statements in a program that they can use `VARS` in, and these functions: `f(i64, u8) -> double`,
/// `h() -> i64` and `k() -> [3]i64`.
///
/// # Arguments
/// - `statements`: the statements, which must not exit the function.
///
/// # Returns
/// The program's source. The function with the statements comes first.
fn in_function(statements: &str) -> String {
    let args = VARS
        .map(|(name, ty)| format!("{name}: {ty}"))
        .join(", ");
    format!(
        "fn test({args}) -> void {{ {statements} }}
         fn f(x: i64, y: u8) -> f64 {{ result 1.0f64; }}
         fn h() -> i64 {{ result 1i64; }}
         fn k() -> [3]i64 {{ let [3]i64 x; result x; }}"
    )
}

/// Parses a program, but does not resolve it.
///
/// # Arguments
/// - `source`: the program's source.
///
/// # Returns
/// The program, and the context to resolve it with.
///
/// # Panics
/// If `source` does not parse.
fn parse_program(source: &str) -> (Program, CompilerContext<'static>) {
    let program = parse(Program::parser(), source).expect(source);
    let ctx = CompilerContext::leak();
    (program, ctx)
}

/// Asserts that a program has no type errors.
///
/// # Arguments
/// - `source`: the program's source.
///
/// # Panics
/// If `source` does not parse or resolve.
fn assert_accepts(source: &str) {
    let (program, ctx) = parse_program(source);
    HirResolver::resolve(program, ctx).expect(source);
}

/// Asserts that a program has a type error.
///
/// # Arguments
/// - `source`: the program's source.
/// - `message`: text that one of its errors must contain.
///
/// # Panics
/// If `source` does not parse, has no type error, or only has different ones.
///
/// # Examples
/// ```ignore
/// assert_rejects(&in_function("*i;"), "not a pointer");
/// ```
fn assert_rejects(source: &str, message: &str) {
    let (program, ctx) = parse_program(source);
    let Err(diagnostics) = HirResolver::resolve(program, ctx) else {
        panic!("no type error: {source}");
    };
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains(message)),
        "wrong type errors {diagnostics:?}: {source}"
    );
}

/// Asserts that a program has exactly the given name and type errors. It may have parse errors too.
///
/// # Arguments
/// - `source`: the program's source.
/// - `messages`: text that each error must contain, in the order that they are found.
///
/// # Panics
/// If `source` has more, fewer or different errors.
///
/// # Examples
/// ```ignore
/// assert_errors("fn f() -> void { x; y; }", &["variable x", "variable y"]);
/// ```
fn assert_errors(source: &str, messages: &[&str]) {
    let (program, _) = Program::parse(source);
    let diagnostics = HirResolver::resolve(program, CompilerContext::leak())
        .err()
        .unwrap_or_default();
    assert!(
        diagnostics.len() == messages.len()
            && diagnostics
                .iter()
                .zip(messages)
                .all(|(diagnostic, message)| diagnostic.message.contains(message)),
        "expected {messages:?}, got {diagnostics:?}: {source}"
    );
}

/// Asserts that an expression checks, and that the HIR has the right type for it.
///
/// # Arguments
/// - `expr`: the expression's source, which can use everything that `in_function` declares.
/// - `ty`: the source of the type it must have.
///
/// # Panics
/// If `expr` does not parse or resolve, or has a different type.
///
/// # Examples
/// ```ignore
/// assert_type("a[0i64]", "i64");
/// ```
fn assert_type(expr: &str, ty: &str) {
    let (program, ctx) = parse_program(&in_function(&format!("{expr};")));
    let hir = HirResolver::resolve(program, ctx).expect(expr);

    let ProgramItem::Fn(function) = &hir.items[0].inner;
    let Statement::Expr(checked) = &function.body.statements[0].inner else {
        panic!("not an expression: {expr}");
    };
    let actual = checked.inner.ty;
    let expected = ctx
        .type_arena
        .resolve_type(&parse(ParsedType::parser(), ty).expect(ty))
        .expect(ty);
    assert_eq!(actual, expected, "`{expr}` is {:?}, not {ty}", *actual);
}

/// Asserts that an `i64` expression can be assigned to and have its address taken.
///
/// # Arguments
/// - `expr`: the expression's source, which can use everything that `in_function` declares.
///
/// # Panics
/// If `expr` does not check, or can't be used as an lvalue.
///
/// # Examples
/// ```ignore
/// assert_lvalue("a[0i64]");
/// ```
fn assert_lvalue(expr: &str) {
    assert_type(&format!("({expr}) = 1i64"), "i64");
    assert_type(&format!("&({expr})"), "*i64");
}

/// Asserts that an `i64` expression checks, but can't be assigned to.
///
/// # Arguments
/// - `expr`: the expression's source, which can use everything that `in_function` declares.
///
/// # Panics
/// If `expr` does not check, or can be assigned to.
///
/// # Examples
/// ```ignore
/// assert_rvalue("i + 1i64");
/// ```
fn assert_rvalue(expr: &str) {
    assert_type(expr, "i64");
    assert_rejects(
        &in_function(&format!("({expr}) = 1i64;")),
        "cannot be an lvalue",
    );
}

#[test]
fn test_primitives() {
    let cases = [
        ("1i64", "i64"),
        ("1.5f64", "f64"),
        ("true", "bool"),
        ("'a'", "u8"),
        // a pointer to an array, which has room for the terminating 0
        ("\"abc\"", "*[4]u8"),
        ("(*\"abc\")[0i64]", "u8"),
        ("(1.5f64)", "f64"),
        ("f(1i64, 'a')", "f64"),
        ("putchar('a')", "void"),
        ("getchar()", "i32"),
    ];

    for (expr, ty) in cases.into_iter().chain(VARS) {
        assert_type(expr, ty);
    }
}

/// The integer types, and an expression of each: declared by `in_integer_function`.
const INTEGERS: [(&str, &str); 6] = [
    ("i_8", "i8"),
    ("u_8", "u8"),
    ("i_32", "i32"),
    ("u_32", "u32"),
    ("i_64", "i64"),
    ("u_64", "u64"),
];

/// Wraps statements in a function that can use `INTEGERS`.
///
/// # Arguments
/// - `statements`: the statements, which must not exit the function.
///
/// # Returns
/// The program's source.
fn in_integer_function(statements: &str) -> String {
    let args = INTEGERS
        .map(|(name, ty)| format!("{name}: {ty}"))
        .join(", ");
    format!("fn test({args}) -> void {{ {statements} }}")
}

/// Every operator, with every pair of integer types.
#[test]
fn test_integers() {
    for (var, ty) in INTEGERS {
        for operator in ["+", "-", "*", "/", "%", "&", "|", "^", "<<", ">>"] {
            assert_accepts(&in_integer_function(&format!(
                "let {ty} x = {var} {operator} {var};"
            )));
            for (other, _) in INTEGERS {
                if other != var {
                    assert_rejects(
                        &in_integer_function(&format!("{var} {operator} {other};")),
                        "must have the same type",
                    );
                }
            }
        }
        for operator in ["<", "<=", ">", ">=", "==", "!="] {
            assert_accepts(&in_integer_function(&format!(
                "let bool x = {var} {operator} {var};"
            )));
        }
        assert_accepts(&in_integer_function(&format!(
            "let {ty} x = ~{var}; let [3]u8 a; a[{var}] = 'a';"
        )));

        let negation = in_integer_function(&format!("let {ty} x = -{var};"));
        if ty.starts_with('i') {
            assert_accepts(&negation);
        } else {
            assert_rejects(&negation, "does not take");
        }

        for (other, _) in INTEGERS {
            assert_accepts(&in_integer_function(&format!(
                "let {ty} a = {other} as {ty};
                 let *u8 b = {other} as *u8;
                 let {ty} c = b as {ty};
                 let {ty} d = 1.5f64 as {ty};
                 let {ty} e = 'a' as {ty};
                 let f64 f = {other} as f64;
                 let u8 g = {other} as u8;"
            )));
        }
    }
}

/// A number literal has the type that it ends in.
#[test]
fn test_literal_types() {
    let suffixes = ["i8", "u8", "i32", "u32", "i64", "u64"];
    for ty in suffixes {
        for value in ["1", "0x1", "0b1"] {
            assert_type(&format!("{value}{ty}"), ty);
        }
        for other in suffixes {
            if other != ty {
                assert_rejects(
                    &in_function(&format!("let {ty} x = 1{other};")),
                    "is not the same as initialization type",
                );
            }
        }
    }
    for ty in ["f32", "f64"] {
        assert_type(&format!("1.0{ty}"), ty);
    }
}

/// The largest and smallest literal of each type.
#[test]
fn test_literal_ranges() {
    for (max, min, ty) in [
        (i8::MAX as u64, 1u64 << 7, "i8"),
        (u8::MAX as u64, 0, "u8"),
        (i32::MAX as u64, 1 << 31, "i32"),
        (u32::MAX as u64, 0, "u32"),
        (i64::MAX as u64, 1 << 63, "i64"),
    ] {
        assert_type(&format!("{max}{ty}"), ty);
        let too_large = in_function(&format!("{}{ty};", max + 1));
        assert_rejects(&too_large, "out of range");
        // only the operand of a `-` can be one more
        if min > 0 {
            assert_type(&format!("-{min}{ty}"), ty);
            let too_small = in_function(&format!("-{}{ty};", min + 1));
            assert_rejects(&too_small, "out of range");
            let subtracted = in_function(&format!("1{ty} - {min}{ty};"));
            assert_rejects(&subtracted, "out of range");
        } else {
            let negated = in_function(&format!("-1{ty};"));
            assert_rejects(&negated, "does not take");
        }
    }
    assert_type("18446744073709551615u64", "u64");
}

/// Every binary operator, with every type on the left.
#[test]
fn test_binary() {
    // the operators, the variables they take, and the type they yield if it is not the operands' type
    let cases: [(&[&str], &[&str], Option<&str>); 6] = [
        (&["+", "-", "*", "/", "%"], &["i", "c", "d", "e"], None),
        (&["&", "|", "^"], &["i", "c", "b"], None),
        (&["<<", ">>"], &["i", "c"], None),
        (&["and", "or"], &["b"], None),
        (&["<", "<=", ">", ">="], &["i", "c", "d", "e"], Some("bool")),
        (&["==", "!="], &["i", "c", "d", "e", "b"], Some("bool")),
    ];

    for (operators, allowed, yields) in cases {
        for operator in operators {
            for (var, ty) in VARS {
                let expr = format!("{var} {operator} {var}");
                if !allowed.contains(&var) {
                    assert_rejects(&in_function(&format!("{expr};")), "does not take");
                    continue;
                }
                assert_type(&expr, yields.unwrap_or(ty));

                for (other, _) in VARS {
                    if other != var {
                        assert_rejects(
                            &in_function(&format!("{var} {operator} {other};")),
                            "must have the same type",
                        );
                    }
                }
            }
        }
    }
}

/// Every unary operator that keeps its operand's type, with every type.
#[test]
fn test_unary() {
    let cases: [(&str, &[&str]); 3] = [("-", &["i", "d", "e"]), ("~", &["i", "c"]), ("!", &["b"])];

    for (operator, allowed) in cases {
        for (var, ty) in VARS {
            let expr = format!("{operator}{var}");
            if allowed.contains(&var) {
                assert_type(&expr, ty);
            } else {
                assert_rejects(&in_function(&format!("{expr};")), "does not take");
            }
        }
    }
}

#[test]
fn test_pointers() {
    let cases = [
        ("*p", "i64"),
        ("&i", "*i64"),
        ("&p", "**i64"),
        ("&*p", "*i64"),
        ("**&p", "i64"),
        ("&a", "*[3]i64"),
        ("*&a", "[3]i64"),
    ];

    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
}

#[test]
fn test_pointer_errors() {
    let cases = [
        ("*i;", "not a pointer"),
        ("*a;", "not a pointer"),
        ("1i64 + p;", "must have the same type"),
        // there is no pointer arithmetic, only indexing
        ("p + 1i64;", "does not take"),
        ("p - 1i64;", "does not take"),
    ];

    for (statements, message) in cases {
        assert_rejects(&in_function(statements), message);
    }
}

#[test]
fn test_assignment() {
    let cases = [
        ("i = 1i64", "i64"),
        ("(i) = 1i64", "i64"),
        ("*p = 1i64", "i64"),
        ("a[0i64] = 1i64", "i64"),
        ("(*s)[0i64] = 1i64", "i64"),
        ("a = a", "[3]i64"),
        ("p = &i", "*i64"),
        ("i = i = 1i64", "i64"),
        ("c = 65u8", "u8"),
        // an assignment yields its left side, and a block is an lvalue if the value it came from is
        ("(i = i) = 1i64", "i64"),
        ("{ result i; } = 1i64", "i64"),
    ];

    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
}

#[test]
fn test_assignment_errors() {
    let cases = [
        ("1i64 = 1i64;", "cannot be an lvalue"),
        ("i + 1i64 = 1i64;", "cannot be an lvalue"),
        ("-i = 1i64;", "cannot be an lvalue"),
        ("&i = p;", "cannot be an lvalue"),
        ("f(1i64, 'a') = 1.0f64;", "cannot be an lvalue"),
        ("i = 'a';", "is not the same as assignment type"),
        ("i = p;", "is not the same as assignment type"),
        ("a = s;", "is not the same as assignment type"),
        ("i = {};", "is not the same as assignment type"),
        ("{} = {};", "without a value cannot be an lvalue"),
        ("&loop {};", "without a value cannot be an lvalue"),
    ];

    for (statements, message) in cases {
        assert_rejects(&in_function(statements), message);
    }
}

/// An expression that yields one of several values is an lvalue if all of them are.
#[test]
fn test_lvalues() {
    for expr in [
        "i",
        "(i)",
        "*p",
        "a[0i64]",
        "(*s)[0i64]",
        "(*&a)[0i64]",
        "{ result a; }[0i64]",
        "i = i",
        "{ result i; }",
        "{ if b { result! i; }; result *p; }",
        // only the `result`s that exit the outer block have to be lvalues
        "{ { result 1i64; }; result i; }",
        "loop { result i; }",
        "if b { result i; } else { result a[0i64]; }",
        "if b { result i; } else if b { result *p; } else { result a[0i64]; }",
        "if b { if b { result! i; }; result i; } else { result i; }",
        "while b { result i; } else { result a[0i64]; }",
    ] {
        assert_lvalue(expr);
    }
}

/// `{ result i; } = 1i64` becomes `*{ result &i; } = 1i64`, and so do an `if` and a loop.
#[test]
fn test_lvalue_lowering() {
    for expr in [
        "{ result i; }",
        "if b { result i; } else { result i; }",
        "while b { result i; } else { result i; }",
    ] {
        let (program, ctx) = parse_program(&in_function(&format!("&{expr};")));
        let hir = HirResolver::resolve(program, ctx).expect(expr);
        let ProgramItem::Fn(function) = &hir.items[0].inner;

        if let Statement::Expr(expr) = &function.body.statements[0].inner
            && let RValueKind::AddressOf(lvalue) = &expr.kind
            && let LValueKind::Deref(pointer) = &lvalue.kind
        {
            let blocks = match &pointer.kind {
                RValueKind::Block(block) => vec![block],
                RValueKind::If(if_expr) => vec![
                    &if_expr.branches[0].body,
                    if_expr.otherwise.as_ref().unwrap(),
                ],
                RValueKind::Loop(loop_expr) => {
                    vec![&loop_expr.body, loop_expr.otherwise.as_ref().unwrap()]
                }
                _ => panic!("not a block, if or loop"),
            };
            for block in blocks {
                let result = &block.result.as_ref().unwrap().expr;
                assert!(matches!(result.kind, RValueKind::AddressOf(_)));
                assert_eq!(result.ty, pointer.ty);
            }
        } else {
            panic!("not the address of a dereference: {expr}");
        }
    }
}

#[test]
fn test_rvalues() {
    for expr in ["1i64", "i + i", "-i", "h()", "-(i)"] {
        assert_rvalue(expr);
    }
}

/// `&` needs an lvalue just as assignment does.
#[test]
fn test_address_of_rvalue() {
    for expr in ["1i64", "(i + 1i64)", "&i", "-i", "h()", "(&a as *[]i64)"] {
        assert_rejects(&in_function(&format!("&{expr};")), "cannot be an lvalue");
    }
}

/// A block is only an lvalue if every `result` that exits it is, whatever their order.
#[test]
fn test_block_rvalues() {
    for expr in [
        "{ result 1i64; }",
        // several `result`s for one block
        "{ if b { result! i; }; result 1i64; }",
        "{ if b { result! 1i64; }; result i; }",
        "loop { if b { result! i; }; result 1i64; }",
        // the branches of an `if`
        "if b { result i; } else { result 1i64; }",
        "if b { result 1i64; } else { result i; }",
        "if b { result i; } else if b { result 1i64; } else { result i; }",
        // the body and the `else` of a `while`
        "while b { result i; } else { result 1i64; }",
        "while b { result 1i64; } else { result i; }",
        // an rvalue inside one branch, passed out through the expressions around it
        "if b { if b { result! 1i64; }; result i; } else { result i; }",
        "{ result if b { result i; } else { result 1i64; }; }",
    ] {
        assert_rvalue(expr);
    }
}

/// An assignment yields its left side, so it is an lvalue even if the value it stores is not.
#[test]
fn test_assignment_lvalues() {
    for expr in ["i = 1i64", "i = i = 1i64", "i = i + 1i64"] {
        assert_lvalue(expr);
    }
}

/// Only an array that is an lvalue can be indexed, even just to read from it.
#[test]
fn test_index_rvalues() {
    for expr in ["k()[0i64]", "{ result k(); }[0i64]"] {
        assert_rejects(&in_function(&format!("{expr};")), "cannot be an lvalue");
    }
}

#[test]
fn test_index() {
    let cases = [
        ("a[0i64]", "i64"),
        ("a[i]", "i64"),
        ("(*s)[0i64]", "i64"),
        ("&a[1i64]", "*i64"),
        ("(*&a)[0i64]", "i64"),
    ];
    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
    assert_accepts(&in_function(
        "let [2][3]i64 m;
         let [3]i64 row = m[1i64];
         let i64 x = m[1i64][2i64];
         m[1i64][2i64] = x;
         let [2]*i64 q;
         q[0i64] = &i;
         *q[0i64] = 1i64;",
    ));

    for (statements, message) in [
        ("i[0i64];", "cannot index i64"),
        ("p[0i64];", "cannot index *i64"),
        ("s[0i64];", "cannot index *[]i64"),
        ("a[b];", "an index must be an integer, got bool"),
        ("a[a];", "an index must be an integer, got [3]i64"),
        ("(*s)[d];", "an index must be an integer, got f64"),
    ] {
        assert_rejects(&in_function(statements), message);
    }
}

/// Numbers cast to each other, ints to pointers and back, and a pointer to an array to a pointer to a slice
/// of the same elements.
#[test]
fn test_cast() {
    for from in ["i", "c", "d", "e"] {
        for to in ["i64", "u8", "f64", "f32"] {
            assert_type(&format!("{from} as {to}"), to);
        }
    }
    for to in ["*i64", "**u8", "*[3]i64", "*[]i64"] {
        assert_type(&format!("i as {to}"), to);
    }
    for from in ["p", "&p", "&a", "s"] {
        assert_type(&format!("{from} as i64"), "i64");
    }
    assert_type("&a as *[]i64", "*[]i64");
    assert_type("\"abc\" as *[]u8", "*[]u8");
    assert_lvalue("(*(&a as *[]i64))[0i64]");
    assert_accepts(&in_function(
        "let *[]i64 x = &a as *[]i64;
         let [2][3]i64 m;
         let *[][3]i64 rows = &m as *[][3]i64;
         let *[]i64 row = &m[0i64] as *[]i64;",
    ));
}

#[test]
fn test_cast_errors() {
    for (statements, message) in [
        ("b as i64;", "cannot cast bool to i64"),
        ("i as bool;", "cannot cast i64 to bool"),
        ("a as i64;", "cannot cast [3]i64 to i64"),
        ("d as *i64;", "cannot cast f64 to *i64"),
        ("p as f64;", "cannot cast *i64 to f64"),
        ("(i as u8) = 'a';", "cannot be an lvalue"),
        ("p as *[]i64;", "cannot cast *i64 to *[]i64"),
        ("s as *[]i64;", "cannot cast *[]i64 to *[]i64"),
        // the cast is between pointers, not the arrays themselves
        ("a as *[]i64;", "cannot cast [3]i64 to *[]i64"),
        ("&a as []i64;", "cannot cast *[3]i64 to []i64"),
        ("&a as f64;", "cannot cast *[3]i64 to f64"),
        ("&a as *i64;", "cannot cast *[3]i64 to *i64"),
        ("&a as *[3]i64;", "cannot cast *[3]i64 to *[3]i64"),
        ("&a as *[]u8;", "their elements have different types"),
        ("&k() as *[]i64;", "cannot be an lvalue"),
        ("(&a as *[]i64) = s;", "cannot be an lvalue"),
    ] {
        assert_rejects(&in_function(statements), message);
    }
}

#[test]
fn test_declaration() {
    assert_accepts(&in_function(
        "let i64 x;
         let i64 y = 1i64;
         let *i64 q = &y;
         let *[4]u8 t = \"abc\";
         let [3]i64 u = a;
         let f64 z = f(x, 'a');",
    ));

    for statements in [
        "let i64 x = 1.5f64;",
        "let i64 x = p;",
        "let *i64 x = 1i64;",
        "let [2]i64 x = a;",
        "let *[]i64 x = &a;",
    ] {
        assert_rejects(
            &in_function(statements),
            "is not the same as initialization type",
        );
    }
}

#[test]
fn test_call_errors() {
    for (statements, message) in [
        ("f('a', 'a');", "argument 1 of `f` must be i64, got u8"),
        ("f(1i64, i);", "argument 2 of `f` must be u8, got i64"),
        ("f(p, 'a');", "argument 1 of `f` must be i64, got *i64"),
        ("putchar(i);", "argument 1 of `putchar` must be u8, got i64"),
        ("f();", "arguments for `f`: expected 2, got 0"),
        ("f(1i64);", "arguments for `f`: expected 2, got 1"),
        (
            "f(1i64, 'a', 1i64);",
            "arguments for `f`: expected 2, got 3",
        ),
    ] {
        assert_rejects(&in_function(statements), message);
    }
}

/// A block's type comes from the `result`s that exit it, wherever they are.
#[test]
fn test_block() {
    let cases = [
        ("{}", "void"),
        ("{ 1i64; }", "void"),
        ("{ result 1i64; }", "i64"),
        ("{ result {}; }", "void"),
        ("{ { result 'a'; }; result 1i64; }", "i64"),
        ("{ { result! 1i64; }; result 2i64; }", "i64"),
        (
            "{ { { result!! 1i64; }; result 'a'; }; result 2i64; }",
            "i64",
        ),
        ("{ if b { result! 1i64; }; result 2i64; }", "i64"),
    ];

    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
}

#[test]
fn test_block_errors() {
    for statements in [
        "{ { result! 1i64; }; result 'a'; };",
        "{ if b { result! 1i64; }; result 'a'; };",
    ] {
        assert_rejects(&in_function(statements), "but an earlier result");
    }
    assert_rejects(
        &in_function("{ result!! 1i64; };"),
        "result!! has no block to exit",
    );
}

/// Nothing can come after a `result`, whatever its type and whichever block it exits.
#[test]
fn test_statement_after_result() {
    for statements in [
        "{ result 1i64; i; };",
        "{ result {}; i; };",
        "{ result 1i64; result 2i64; };",
        "{ result 1i64;; };",
        "{ if b { result! 1i64; i; }; result 2i64; };",
        "loop { result 1i64; i; };",
    ] {
        assert_rejects(
            &in_function(statements),
            "`result` must be the last statement in its block",
        );
    }
}

/// A block has to end in a `result`, unless its type is void or reaching the end runs it again.
#[test]
fn test_undefined_result() {
    let no_result = "this block yields i64, so it must end in a `result`";
    for (statements, message) in [
        ("{ if b { result! 1i64; }; };", no_result),
        (
            "if b { result 1i64; };",
            "this `if` yields i64, so it must have an `else`",
        ),
        (
            "if b { result 1i64; } else if b { result 2i64; };",
            "this `if` yields i64, so it must have an `else`",
        ),
        (
            "if b { if b { result! 1i64; }; } else { result 2i64; };",
            no_result,
        ),
        (
            "while b { result 1i64; };",
            "this `while` yields i64, so it must have an `else`",
        ),
        (
            "while b { result 1i64; } else { if b { result! 2i64; }; };",
            no_result,
        ),
    ] {
        assert_rejects(&in_function(statements), message);
    }
    assert_accepts(&in_function(
        "if b { i = 1i64; };
         while b { i = 1i64; };
         { i = 1i64; };
         loop { if b { result! 1i64; }; };
         while b { if b { result! 1i64; }; } else { result 2i64; };",
    ));
}

#[test]
fn test_if() {
    let cases = [
        ("if b {}", "void"),
        ("if b {} else {}", "void"),
        (
            "if b { result 1i64; } else if b { result 2i64; } else { result 3i64; }",
            "i64",
        ),
    ];

    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
}

#[test]
fn test_if_errors() {
    let cases = [
        ("if i {};", "If condition must be of type bool"),
        ("if b {} else if i {};", "If condition must be of type bool"),
        (
            "if b { result 1i64; } else { result 'a'; };",
            "yields u8, but an earlier block of the same `if` yields i64",
        ),
        (
            "if b { result 1i64; } else if b { result 'a'; };",
            "yields u8, but an earlier block of the same `if` yields i64",
        ),
        (
            "if b { result 1i64; } else {};",
            "yields void, but an earlier block of the same `if` yields i64",
        ),
    ];

    for (statements, message) in cases {
        assert_rejects(&in_function(statements), message);
    }
}

#[test]
fn test_loop() {
    let cases = [
        ("loop {}", "void"),
        ("loop { result 1i64; }", "i64"),
        ("loop { if b { result! 1i64; }; }", "i64"),
    ];

    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
}

/// The body and the `else`, if there is one, must yield the same type.
#[test]
fn test_while() {
    let cases = [
        ("while b {}", "void"),
        ("while b {} else {}", "void"),
        ("while b { result 1i64; } else { result 2i64; }", "i64"),
        // `result!` in the `else` exits the block around the loop
        ("{ while b {} else { result! 1i64; }; result 2i64; }", "i64"),
        // and so does `result!` in the condition, which is not part of the body
        (
            "{ while { if b { result!! 1i64; }; result b; } {}; result 2i64; }",
            "i64",
        ),
    ];

    for (expr, ty) in cases {
        assert_type(expr, ty);
    }
}

#[test]
fn test_while_errors() {
    let cases = [
        ("while i {};", "Loop condition must be of type bool"),
        (
            "while b { result 1i64; } else {};",
            "While loop block has type",
        ),
        (
            "while b {} else { result 1i64; };",
            "While loop block has type",
        ),
        (
            "while b { result 1i64; } else { result 'a'; };",
            "While loop block has type",
        ),
    ];

    for (statements, message) in cases {
        assert_rejects(&in_function(statements), message);
    }
}

#[test]
fn test_function() {
    assert_accepts(
        "fn a() -> void {}
         fn b() -> i64 { result 1i64; }
         fn c(x: *u8) -> *u8 { result x; }
         fn d(x: bool) -> i64 { if x { result! 1i64; }; result 2i64; }",
    );

    for source in [
        "fn f() -> i64 {}",
        "fn f() -> void { result 1i64; }",
        "fn f() -> i64 { result 'a'; }",
        "fn f(x: i64) -> i64 { result &x; }",
        // every function is checked, not just the first
        "fn f() -> void {} fn g() -> i64 {}",
    ] {
        assert_rejects(source, "match its return type");
    }
}

/// Errors show types as they are written in the source.
#[test]
fn test_type_names() {
    for (var, ty) in VARS {
        assert_rejects(
            &in_function(&format!("let void x = {var};")),
            &format!("Declaration type void is not the same as initialization type {ty}"),
        );
    }
}

/// An error in one part of an expression, statement or program doesn't hide the errors in the others.
#[test]
fn test_every_error() {
    let cases: [(&str, &[&str]); 12] = [
        ("v + w;", &["variable v", "variable w"]),
        ("v = w;", &["variable v", "variable w"]),
        ("v[w];", &["variable v", "variable w"]),
        ("i[b];", &["must be an integer", "cannot index i64"]),
        ("f(v, w);", &["variable v", "variable w"]),
        ("f(i, c, v);", &["expected 2, got 3", "variable v"]),
        ("missing(v);", &["fn missing", "variable v"]),
        ("&(v + w);", &["an lvalue", "variable v", "variable w"]),
        (
            "if v { w; } else if i { x; } else { y; };",
            &[
                "variable v",
                "variable w",
                "must be of type bool",
                "variable x",
                "variable y",
            ],
        ),
        (
            "while v { w; } else { x; };",
            &["variable v", "variable w", "variable x"],
        ),
        (
            "{ result v; w; };",
            &["must be the last", "variable v", "variable w"],
        ),
        ("{ result!! v; };", &["no block to exit", "variable v"]),
    ];

    for (statements, messages) in cases {
        assert_errors(&in_function(statements), messages);
    }
    assert_errors(
        "fn f() -> void { v; } fn f() -> i64 { w; }",
        &["defined twice", "variable v", "variable w", "return type"],
    );
}

/// Something that is only wrong because of an earlier error is not reported.
#[test]
fn test_follow_on_errors() {
    let cases: [(&str, &[&str]); 10] = [
        // the variable is declared even if its initializer has an error
        ("let i64 x = v; x + i;", &["variable v"]),
        ("let i64 x = b; x + i;", &["same as initialization type"]),
        // the type of what has an error is unknown, and matches any type
        ("let i64 x = { result v; };", &["variable v"]),
        ("if b { result v; } else { result i; };", &["variable v"]),
        ("while b { result i; } else { result v; };", &["variable v"]),
        ("{ if b { result! v; }; result i; };", &["variable v"]),
        // so is the type of something whose parts have different types
        (
            "let i64 x = { if b { result! i; }; if b { result! c; }; result c; };",
            &["but an earlier result"],
        ),
        (
            "let bool x = if b { result i; } else if b { result c; } else { result c; };",
            &["but an earlier block"],
        ),
        (
            "if b { result i; } else if b { result c; };",
            &["but an earlier block"],
        ),
        (
            "let bool x = while b { result i; } else { result c; };",
            &["While loop block has type"],
        ),
    ];

    for (statements, messages) in cases {
        assert_errors(&in_function(statements), messages);
    }
}

/// An item that didn't parse may have been any function that can't be found.
#[test]
fn test_unparsed_item() {
    assert_errors("fn f() -> void { g(v); } fn g( -> void {}", &["variable v"]);
}

/// A statement that didn't parse may have declared a variable or been a `result`.
#[test]
fn test_unparsed_statement() {
    let cases: [(&str, &[&str]); 4] = [
        ("fn f() -> void { let i64 x = ); x; { x; }; }", &[]),
        ("fn f() -> i64 { result ); }", &[]),
        ("fn f() -> i64 { { result! ); }; }", &[]),
        // it can't have declared a variable for the statements before it
        ("fn f() -> void { v; let i64 x = ); }", &["variable v"]),
    ];

    for (source, messages) in cases {
        assert_errors(source, messages);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
