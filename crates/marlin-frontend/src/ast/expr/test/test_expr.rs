// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Tests for the expression parser (operators and their precedence) and the primary expression parser.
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

use super::AssignmentExpr;
use super::BinaryExpr;
use super::BinaryOperator;
use super::CastExpr;
use super::Expr;
use super::FieldExpr;
use super::IndexExpr;
use super::PrimaryExpr;
use super::UnaryExpr;
use super::UnaryOperator;
use crate::ast::BasicType;
use crate::ast::test_utils::assert_error;
use crate::ast::test_utils::at;
use crate::ast::test_utils::boxed_var;
use crate::ast::test_utils::expr;
use crate::ast::test_utils::label;
use crate::ast::test_utils::parse;
use crate::ast::test_utils::statement;
use crate::ast::test_utils::token;
use crate::ast::test_utils::ty;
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

/// Writes an expression in prefix form, to show how it was grouped: `a + b` is `(Plus a b)`.
///
/// # Arguments
/// - `expr`: the expression, whose operands must all be variables or operators.
///
/// # Panics
/// If there is any other primary expression in `expr`.
fn show(expr: &Expr) -> String {
    match expr {
        Expr::Assignment(node) => {
            format!("(Assign {} {})", show(&node.assignee), show(&node.expr))
        }
        Expr::Binary(node) => {
            format!(
                "({:?} {} {})",
                node.operator.inner,
                show(&node.left),
                show(&node.right)
            )
        }
        Expr::Unary(node) => format!("({:?} {})", node.operator.inner, show(&node.expr)),
        Expr::Deref(expr) => format!("(Deref {})", show(expr)),
        Expr::AddressOf(expr) => format!("(AddressOf {})", show(expr)),
        Expr::Index(node) => format!("(Index {} {})", show(&node.base), show(&node.index)),
        Expr::Field(node) => format!("(Field {} {})", show(&node.expr), node.field_name.inner),
        // without the type, which has no effect on the grouping
        Expr::Cast(node) => format!("(As {})", show(&node.expr)),
        Expr::Primary(node) => match &node.inner {
            PrimaryExpr::Var(var) => var.name.inner.clone(),
            other => panic!("not a variable: {other:?}"),
        },
    }
}

/// Asserts how expressions are grouped.
///
/// # Arguments
/// - `cases`: each source, with the grouping expected of it in the form `show` writes.
///
/// # Panics
/// If a source doesn't parse, or is grouped differently.
fn assert_grouping(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        let expr = parse(Expr::parser(statement()), source).expect(source);
        assert_eq!(show(&expr), *expected, "{source}");
    }
}

#[test]
fn test_expr_nodes() {
    let assignment = AssignmentExpr { assignee: boxed_var("a", 1), expr: boxed_var("b", 5) };
    let binary = BinaryExpr {
        left: boxed_var("a", 1),
        operator: at(BinaryOperator::Plus, 3, 3),
        right: boxed_var("b", 5),
    };
    let unary = UnaryExpr {
        operator: at(UnaryOperator::Negative, 1, 1),
        expr: boxed_var("a", 2),
    };
    let operand = boxed_var("a", 2).inner;
    let cast = CastExpr { expr: boxed_var("a", 1), cast_ty: ty(BasicType::I64, 6, 8) };
    let index = IndexExpr { base: boxed_var("a", 1), index: boxed_var("b", 3) };
    let field = FieldExpr {
        expr: boxed_var("a", 1),
        field_name: at("b".to_string(), 3, 3),
    };

    let cases = [
        ("a = b", Expr::Assignment(at(assignment, 1, 5))),
        ("a + b", Expr::Binary(at(binary, 1, 5))),
        ("-a", Expr::Unary(at(unary, 1, 2))),
        ("*a", Expr::Deref(at(operand.clone(), 1, 2))),
        ("&a", Expr::AddressOf(at(operand, 1, 2))),
        ("a as i64", Expr::Cast(at(cast, 1, 8))),
        ("a[b]", Expr::Index(at(index, 1, 4))),
        ("a.b", Expr::Field(at(field, 1, 3))),
    ];

    for (source, expected) in cases {
        assert_eq!(
            parse(Expr::parser(statement()), source),
            Ok(expected),
            "{source}"
        );
    }
}

/// One operator from each precedence level, from loosest to tightest and then the reverse.
#[test]
fn test_expr_precedence() {
    assert_grouping(&[
        (
            "a = b or c and d | e ^ f & g == h < i << j + k * -l[m] as i64",
            "(Assign a (Or b (And c (BitwiseOr d (BitwiseXor e (BitwiseAnd f (Equal g (Less h \
             (LeftShift i (Plus j (Times k (As (Negative (Index l m))))))))))))))",
        ),
        (
            "-a as i64 * b + c << d < e == f & g ^ h | i and j or k = l",
            "(Assign (Or (And (BitwiseOr (BitwiseXor (BitwiseAnd (Equal (Less (LeftShift (Plus \
             (Times (As (Negative a)) b) c) d) e) f) g) h) i) j) k) l)",
        ),
        // a field access binds as tightly as an index
        ("*a.b", "(Deref (Field a b))"),
        ("a.b as i64 * c.d", "(Times (As (Field a b)) (Field c d))"),
    ]);
}

/// Every operator, chained with the others of its precedence level.
#[test]
fn test_expr_associativity() {
    assert_grouping(&[
        ("a = b = c", "(Assign a (Assign b c))"),
        ("a or b or c", "(Or (Or a b) c)"),
        ("a and b and c", "(And (And a b) c)"),
        ("a | b | c", "(BitwiseOr (BitwiseOr a b) c)"),
        ("a ^ b ^ c", "(BitwiseXor (BitwiseXor a b) c)"),
        ("a & b & c", "(BitwiseAnd (BitwiseAnd a b) c)"),
        ("a == b != c", "(NotEqual (Equal a b) c)"),
        (
            "a < b <= c > d >= e",
            "(GreaterEqual (Greater (LessEqual (Less a b) c) d) e)",
        ),
        ("a << b >> c", "(RightShift (LeftShift a b) c)"),
        ("a + b - c", "(Minus (Plus a b) c)"),
        ("a * b / c % d", "(Modulo (Divide (Times a b) c) d)"),
        (
            "*&!-~a",
            "(Deref (AddressOf (Not (Negative (BitwiseNot a)))))",
        ),
        ("a as i64 as u8", "(As (As a))"),
        // a `*`, `[` or `.` after the type is not part of it
        ("a as i64 * b", "(Times (As a) b)"),
        ("a as *i64[b]", "(Index (As a) b)"),
        ("a * b as *i64[c]", "(Times a (Index (As b) c))"),
        ("a as S.b", "(Field (As a) b)"),
        ("a[b][c]", "(Index (Index a b) c)"),
        ("a.b.c", "(Field (Field a b) c)"),
        ("a.b[c].d", "(Field (Index (Field a b) c) d)"),
    ]);
}

/// The `{` of a body is not mistaken for the start of a struct literal.
#[test]
fn test_struct_literal_condition() {
    for source in ["while a {}", "while a.b {}", "while S.{} {}"] {
        let expr = parse(Expr::parser(statement()), source).expect(source);
        let Expr::Primary(primary) = expr else {
            panic!("{source}: {expr:?}")
        };
        assert!(matches!(primary.inner, PrimaryExpr::Loop(_)), "{source}");
    }
}

#[test]
fn test_expr_errors() {
    let cases = [
        (
            "a b",
            at(Token::Identifier("b".to_string()), 3, 3),
            label("operator"),
        ),
        ("+a", at(Token::Plus, 1, 1), label("expression")),
        ("a = ;", at(Token::Semicolon, 5, 5), label("expression")),
        ("a + ;", at(Token::Semicolon, 5, 5), label("expression")),
        ("-;", at(Token::Semicolon, 2, 2), label("expression")),
        ("a as ;", at(Token::Semicolon, 6, 6), label("type")),
        ("a[]", at(Token::RightSquare, 3, 3), label("expression")),
        (
            "a[b;",
            at(Token::Semicolon, 4, 4),
            token(Token::RightSquare),
        ),
        ("a.;", at(Token::Semicolon, 3, 3), label("identifier")),
    ];

    for (source, found, expected) in cases {
        assert_error(Expr::parser(statement()), source, found, expected);
    }
}

#[test]
fn test_primary_expr() {
    let parse = |source| parse(PrimaryExpr::parser(statement(), expr()), source);

    assert!(matches!(parse("loop {}"), Ok(PrimaryExpr::Loop(_))));
    assert!(matches!(parse("if a {}"), Ok(PrimaryExpr::If(_))));
    assert!(matches!(parse("{}"), Ok(PrimaryExpr::Block(_))));
    assert!(matches!(parse("3i64"), Ok(PrimaryExpr::Literal(_))));
    assert!(matches!(parse("f()"), Ok(PrimaryExpr::Call(_))));
    assert!(matches!(parse("f"), Ok(PrimaryExpr::Var(_))));

    // the outer span includes the parentheses
    let inner = boxed_var("a", 2).inner;
    assert_eq!(parse("(a)"), Ok(PrimaryExpr::Parens(at(inner, 1, 3))));
}

#[test]
fn test_primary_expr_errors() {
    let cases = [
        (";", at(Token::Semicolon, 1, 1), label("expression")),
        ("();", at(Token::RightParen, 2, 2), label("variable")),
        ("(a;", at(Token::Semicolon, 3, 3), token(Token::RightParen)),
    ];

    for (source, found, expected) in cases {
        assert_error(
            PrimaryExpr::parser(statement(), expr()),
            source,
            found,
            expected,
        );
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
