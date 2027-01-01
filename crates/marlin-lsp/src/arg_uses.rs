// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Finds where the arguments of functions are used, for highlighting.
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

use marlin_frontend::hir::BlockExpr;
use marlin_frontend::hir::LValue;
use marlin_frontend::hir::LValueKind;
use marlin_frontend::hir::Program;
use marlin_frontend::hir::ProgramItem;
use marlin_frontend::hir::RValue;
use marlin_frontend::hir::RValueKind;
use marlin_frontend::hir::Statement;
use marlin_frontend::hir::VarId;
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

/// Finds where the arguments of functions are used.
///
/// # Arguments
/// - `program`: the resolved program.
///
/// # Returns
/// Where each use starts. The declarations of the arguments are not included.
///
/// # Examples
/// ```ignore
/// arg_uses(&hir); // for `fn f(a: i32) -> i32 { result a; }`, the `a` after `result`
/// ```
pub fn arg_uses(program: &Program) -> BTreeSet<Position> {
    let mut result = BTreeSet::new();
    for item in &program.items {
        match &item.inner {
            ProgramItem::Fn(fn_item) => {
                let mut uses = vec![];
                collect_block(&fn_item.body, &mut uses);
                result.extend(
                    uses.into_iter()
                        .filter(|(id, _)| {
                            fn_item
                                .args
                                .iter()
                                .any(|(_, _, arg)| arg == id)
                        })
                        .map(|(_, start)| start),
                );
            }
        }
    }
    result
}

/// Collects the variables used in a block.
///
/// # Arguments
/// - `block`: the block.
/// - `uses`: the list to append each variable to, with where its use starts.
fn collect_block(block: &BlockExpr, uses: &mut Vec<(VarId, Position)>) {
    for statement in &block.statements {
        match &statement.inner {
            Statement::Declaration(declaration) => {
                if let Some(expr) = &declaration.expr {
                    collect_rvalue(expr, uses);
                }
            }
            Statement::Expr(expr) => collect_rvalue(expr, uses),
        }
    }
    if let Some(result) = &block.result {
        collect_rvalue(&result.expr, uses);
    }
}

/// Collects the variables used in an lvalue.
///
/// # Arguments
/// - `lvalue`: the lvalue.
/// - `uses`: the list to append each variable to, with where its use starts.
fn collect_lvalue(lvalue: &LValue, uses: &mut Vec<(VarId, Position)>) {
    match &lvalue.kind {
        LValueKind::Var(var) => uses.push((var.id, var.name.span.start)),
        LValueKind::Deref(pointer) => collect_rvalue(pointer, uses),
        LValueKind::Index(index) => {
            collect_lvalue(&index.base, uses);
            collect_rvalue(&index.index, uses);
        }
        LValueKind::Assign(assignment) => {
            collect_lvalue(&assignment.assignee, uses);
            collect_rvalue(&assignment.expr, uses);
        }
        LValueKind::Field(field) => collect_lvalue(&field.expr.inner, uses),
    }
}

/// Collects the variables used in an rvalue.
///
/// # Arguments
/// - `rvalue`: the rvalue.
/// - `uses`: the list to append each variable to, with where its use starts.
fn collect_rvalue(rvalue: &RValue, uses: &mut Vec<(VarId, Position)>) {
    match &rvalue.kind {
        RValueKind::Load(lvalue) | RValueKind::AddressOf(lvalue) => collect_lvalue(lvalue, uses),
        RValueKind::Literal(_) => {}
        RValueKind::Binary(binary) => {
            collect_rvalue(&binary.left, uses);
            collect_rvalue(&binary.right, uses);
        }
        RValueKind::Unary(unary) => collect_rvalue(&unary.expr, uses),
        RValueKind::Cast(cast) => collect_rvalue(&cast.expr, uses),
        RValueKind::Call(call) => {
            for arg in &call.args {
                collect_rvalue(arg, uses);
            }
        }
        RValueKind::Block(block) => collect_block(block, uses),
        RValueKind::If(if_expr) => {
            for branch in &if_expr.branches {
                collect_rvalue(&branch.condition, uses);
                collect_block(&branch.body, uses);
            }
            if let Some(otherwise) = &if_expr.otherwise {
                collect_block(otherwise, uses);
            }
        }
        RValueKind::Loop(loop_expr) => {
            if let Some(condition) = &loop_expr.condition {
                collect_rvalue(condition, uses);
            }
            collect_block(&loop_expr.body, uses);
            if let Some(otherwise) = &loop_expr.otherwise {
                collect_block(otherwise, uses);
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
