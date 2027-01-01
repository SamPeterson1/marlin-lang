// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Finds where structs are named, for highlighting.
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

use marlin_frontend::ast::BlockExpr;
use marlin_frontend::ast::Expr;
use marlin_frontend::ast::Literal;
use marlin_frontend::ast::ParsedType;
use marlin_frontend::ast::PrimaryExpr;
use marlin_frontend::ast::Program;
use marlin_frontend::ast::ProgramItem;
use marlin_frontend::ast::Statement;
use marlin_frontend::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// Finds where structs are named: in their definitions, in types and in struct literals. It uses the AST, so
/// it also works for a program with type errors.
///
/// # Arguments
/// - `program`: the parsed program.
///
/// # Returns
/// Where each name starts, even if no struct has that name.
///
/// # Examples
/// ```ignore
/// struct_names(&program); // for `struct S { next: *S }`, both `S`
/// ```
pub fn struct_names(program: &Program) -> BTreeSet<Position> {
    let mut names = BTreeSet::new();
    for item in &program.items {
        match &item.inner {
            ProgramItem::Fn(fn_item) => {
                for (_, ty) in &fn_item.args {
                    collect_type(ty, &mut names);
                }
                collect_type(&fn_item.ret_ty, &mut names);
                collect_block(&fn_item.body, &mut names);
            }
            ProgramItem::Struct(struct_item) => {
                names.insert(struct_item.name.span.start);
                for (_, ty) in &struct_item.fields {
                    collect_type(ty, &mut names);
                }
            }
            ProgramItem::Error => {}
        }
    }
    names
}

/// Collects the struct named in a type, if any.
///
/// # Arguments
/// - `ty`: the type.
/// - `names`: the set to add where the name starts to.
fn collect_type(ty: &ParsedType, names: &mut BTreeSet<Position>) {
    match ty {
        ParsedType::Struct(name) => {
            names.insert(name.span.start);
        }
        ParsedType::Basic(_) => {}
        ParsedType::Ptr(ty) | ParsedType::Slice(ty) => collect_type(ty, names),
        ParsedType::Array(array) => collect_type(&array.ty, names),
    }
}

/// Collects the structs named in a block.
///
/// # Arguments
/// - `block`: the block.
/// - `names`: the set to add where each name starts to.
fn collect_block(block: &BlockExpr, names: &mut BTreeSet<Position>) {
    for statement in &block.statements {
        match &statement.inner {
            Statement::Declaration(declaration) => {
                collect_type(&declaration.declaration_type, names);
                if let Some(expr) = &declaration.expr {
                    collect_expr(expr, names);
                }
            }
            Statement::Result(result) => collect_expr(&result.expr, names),
            Statement::Expr(expr) => collect_expr(expr, names),
            Statement::Empty | Statement::Error => {}
        }
    }
}

/// Collects the structs named in an expression.
///
/// # Arguments
/// - `expr`: the expression.
/// - `names`: the set to add where each name starts to.
fn collect_expr(expr: &Expr, names: &mut BTreeSet<Position>) {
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
        Expr::Deref(expr) | Expr::AddressOf(expr) => collect_expr(expr, names),
        Expr::Index(index) => {
            collect_expr(&index.base, names);
            collect_expr(&index.index, names);
        }
        Expr::Field(field) => collect_expr(&field.expr, names),
        Expr::Cast(cast) => {
            collect_expr(&cast.expr, names);
            collect_type(&cast.cast_ty, names);
        }
        Expr::Primary(primary) => collect_primary(primary, names),
    }
}

/// Collects the structs named in a primary expression.
///
/// # Arguments
/// - `primary`: the primary expression.
/// - `names`: the set to add where each name starts to.
fn collect_primary(primary: &PrimaryExpr, names: &mut BTreeSet<Position>) {
    match primary {
        PrimaryExpr::Literal(literal) => match &literal.value.inner {
            Literal::Struct(struct_literal) => {
                names.insert(struct_literal.ty.span.start);
                for (_, expr) in &struct_literal.fields {
                    collect_expr(expr, names);
                }
            }
            Literal::Int(..) | Literal::Float(..) | Literal::Bool(_) | Literal::String(_) => {}
        },
        PrimaryExpr::Call(call) => {
            for arg in &call.args {
                collect_expr(arg, names);
            }
        }
        PrimaryExpr::Var(_) => {}
        PrimaryExpr::Parens(expr) => collect_expr(expr, names),
        PrimaryExpr::Loop(loop_expr) => {
            if let Some(condition) = &loop_expr.condition {
                collect_expr(condition, names);
            }
            collect_block(&loop_expr.body, names);
            if let Some(otherwise) = &loop_expr.otherwise {
                collect_block(otherwise, names);
            }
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
        PrimaryExpr::Block(block) => collect_block(block, names),
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
