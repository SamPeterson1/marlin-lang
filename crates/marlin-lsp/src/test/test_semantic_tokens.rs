// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the semantic tokens.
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

use std::collections::BTreeSet;

use marlin_frontend::ast::Program;
use marlin_frontend::compiler::CompilerContext;
use marlin_frontend::hir::HirResolver;

use crate::arg_uses::arg_uses;
use crate::semantic_tokens::highlight;
use crate::semantic_tokens::legend;
use crate::struct_names::struct_names;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Highlights a source string, and shows each token's type after it.
///
/// # Arguments
/// - `source`: the source, which must be ASCII so that columns are bytes.
///
/// # Returns
/// Each highlighted token, as `text@type`.
fn labelled(source: &str) -> Vec<String> {
    let legend = legend();
    let lines: Vec<&str> = source.split('\n').collect();
    let (mut line, mut column) = (0, 0);
    let (program, _) = Program::parse(source);
    let struct_names = struct_names(&program);
    let arg_uses = HirResolver::resolve(program, CompilerContext::leak())
        .map(|hir| arg_uses(&hir))
        .unwrap_or_default();
    highlight(source, &arg_uses, &struct_names)
        .iter()
        .map(|token| {
            if token.delta_line > 0 {
                column = 0;
            }
            line += token.delta_line as usize;
            column += token.delta_start as usize;
            let text = &lines[line][column..column + token.length as usize];
            format!("{text}@{}", legend[token.token_type as usize].as_str())
        })
        .collect()
}

#[test]
fn test_highlight() {
    let source = r#"
fn add(a: i32, b: *[]u8) -> bool {
    let f64 x = 1.5f64;

    print("hi\n" as *[]u8); result! a + 'c' == true;
}"#;
    let expected = "fn@keyword add@function a@parameter i32@type b@parameter *@operator u8@type \
        ->@operator bool@type let@keyword f64@type x@variable =@operator 1.5f64@number \
        print@function \"hi\\n\"@string as@keyword *@operator u8@type result!@keyword a@variable \
        +@operator 'c'@number ==@operator true@keyword";

    assert_eq!(labelled(source).join(" "), expected);
}

/// A name is highlighted as a parameter wherever it refers to one, if the program has no errors.
#[test]
fn test_highlight_parameters() {
    let cases = [
        ("a; { a = 1i32; };", "a@parameter a@parameter"),
        ("let i32 b = a; b;", "b@variable a@parameter b@variable"),
        // a variable can have the same name as a parameter
        (
            "a; let i32 a = a; a;",
            "a@parameter a@variable a@parameter a@variable",
        ),
        ("{ let i32 a; a; }; a;", "a@variable a@variable a@parameter"),
        // every kind of expression that a variable can be in
        (
            "a + a; -a; a as i64; f(a); *&a; { result a; };",
            &["a@parameter"; 7].join(" "),
        ),
        (
            "if a == 1i32 { a; } else if a == 2i32 { a; } else { a; };",
            &["a@parameter"; 5].join(" "),
        ),
        (
            "while a == 1i32 { a; } else { a; }; loop { a; };",
            &["a@parameter"; 4].join(" "),
        ),
        (
            "let [3]i32 b; b[a] = a;",
            "b@variable b@variable a@parameter a@parameter",
        ),
    ];

    for (statements, expected) in cases {
        // the `a` in the second function is not a parameter
        let source =
            format!("fn f(a: i32) -> void {{ {statements} }} fn g() -> void {{ let i32 a; }}");
        let names: Vec<_> = labelled(&source)
            .into_iter()
            .filter(|token| token.ends_with("@parameter") || token.ends_with("@variable"))
            .collect();
        assert_eq!(
            names.join(" "),
            format!("a@parameter {expected} a@variable"),
            "{source}"
        );
    }
}

/// The name of a struct is highlighted as a type wherever it is used as one, even if there are errors.
#[test]
fn test_highlight_struct_names() {
    let cases = [
        ("struct S { a: i64, b: *S, c: [2]S }", 3),
        ("fn f(a: S, b: *[]S) -> S {}", 3),
        ("fn f() -> void { let S x; let *S y = &x; }", 2),
        ("fn f() -> void { S.{ a: S.{ } }; (x as *S).a; }", 3),
        // every kind of expression that a struct can be named in
        (
            "fn f() -> void { x = S.{ }; S.{ } + S.{ }; -S.{ }; *S.{ }; &S.{ }; S.{ }[S.{ }]; }",
            8,
        ),
        (
            "fn f() -> void { S.{ }.a; f(S.{ }); (S.{ }); { S.{ }; }; result S.{ }; }",
            5,
        ),
        (
            "fn f() -> void { if S.{ } { S.{ }; } else if S.{ } { S.{ }; } else { S.{ }; }; }",
            5,
        ),
        (
            "fn f() -> void { while S.{ } { S.{ }; } else { S.{ }; }; loop { S.{ }; }; }",
            4,
        ),
    ];
    for (source, count) in cases {
        let names: Vec<_> = labelled(source)
            .into_iter()
            .filter(|token| token.starts_with("S@"))
            .collect();
        assert_eq!(names, vec!["S@type"; count], "{source}");
    }

    // a variable can have the same name as a struct
    let source = "struct S { a: i64 } fn f() -> void { let S S; S * S; }";
    let names: Vec<_> = labelled(source)
        .into_iter()
        .filter(|token| token.starts_with("S@"))
        .collect();
    assert_eq!(
        names,
        ["S@type", "S@type", "S@variable", "S@variable", "S@variable"]
    );
}

#[test]
fn test_highlight_incomplete() {
    assert_eq!(labelled(""), Vec::<String>::new());
    assert_eq!(labelled("fn main("), ["fn@keyword", "main@function"]);
}

#[test]
fn test_highlight_utf16() {
    // 🦀 is 2 UTF-16 code units
    let tokens = highlight("\"🦀\" x", &BTreeSet::new(), &BTreeSet::new());
    assert_eq!((tokens[0].delta_start, tokens[0].length), (0, 4));
    assert_eq!((tokens[1].delta_start, tokens[1].length), (5, 1));
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
