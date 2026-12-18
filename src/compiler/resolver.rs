// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Links each variable to its declaration.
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

use crate::ast::BlockExpr;
use crate::ast::CallExpr;
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::FnItem;
use crate::ast::LoopExpr;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::Statement;
use crate::ast::VarExpr;
use crate::ast::VarId;
use crate::compiler::type_checker::ResolvedType;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// Gives every declaration a fresh `VarId`, and gives every var the id of the declaration it
/// refers to: the one in the nearest enclosing scope with that name.
pub struct Resolver {
    /// Innermost scope last. The bottom scope holds top-level declarations.
    scopes: Vec<HashMap<String, (VarId, ResolvedType)>>,
    next_id: u32,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Resolver {
    pub fn resolve(program: &mut Program) {
        let mut resolver = Self { scopes: vec![HashMap::new()], next_id: 0 };
        resolver.resolve_program(program);
    }

    fn scoped<T>(&mut self, resolve: impl FnOnce(&mut Self) -> T) -> T {
        self.scopes.push(HashMap::new());
        let result = resolve(self);
        self.scopes.pop();
        result
    }

    fn resolve_program(&mut self, program: &mut Program) {
        for item in &mut program.items {
            match item {
                ProgramItem::Fn(fn_item) => self.resolve_fn_item(fn_item),
            }
        }
    }

    fn resolve_fn_item(&mut self, fn_item: &mut FnItem) {
        // all args share one scope around the body (which is a scope of its own, so it can shadow them)
        self.scoped(|resolver| {
            for arg in &mut fn_item.args {
                let id = VarId(resolver.next_id);
                resolver.next_id += 1;
                arg.1 = Some(id);
                let scope = resolver
                    .scopes
                    .last_mut()
                    .expect("pushed by scoped");
                if scope
                    .insert(arg.0.inner.clone(), (id, arg.2.into()))
                    .is_some()
                {
                    panic!("argument `{}` is declared twice", arg.0.inner);
                }
            }
            resolver.resolve_block(&mut fn_item.body);
        });
    }

    fn resolve_statement(&mut self, statement: &mut Statement) {
        match statement {
            Statement::Declaration(declaration) => self.resolve_declaration(&mut declaration.inner),
            Statement::Result(result) => self.resolve_expr(&mut result.expr.inner),
            Statement::Expr(expr) => self.resolve_expr(&mut expr.inner),
        }
    }

    fn resolve_declaration(&mut self, declaration: &mut DeclarationStatement) {
        let id = VarId(self.next_id);
        self.next_id += 1;

        // the initializer is resolved before the name is declared, so `let int x = x` reads the outer `x`
        if let Some(expr) = &mut declaration.expr {
            self.resolve_expr(&mut expr.inner);
        }
        declaration.id = Some(id);

        let name = &declaration.identifier.inner;
        let scope = self
            .scopes
            .last_mut()
            .expect("the bottom scope is never popped");
        if scope
            .insert(
                name.clone(),
                (
                    id,
                    declaration
                        .declaration_type
                        .inner
                        .into(),
                ),
            )
            .is_some()
        {
            panic!("`{name}` is already declared in this scope");
        }
    }

    fn resolve_var(&mut self, var: &mut VarExpr) {
        let name = &var.name.inner;

        let (id, mut ty) = self
            .scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).cloned())
            .unwrap_or_else(|| panic!("`{name}` is not declared"));

        ty.is_lvalue = true;

        var.id = Some(id);
        var.ty = Some(ty);
    }

    fn resolve_expr(&mut self, expr: &mut Expr) {
        match expr {
            Expr::Assignment(assignment) => {
                self.resolve_expr(&mut assignment.inner.assignee.inner);
                self.resolve_expr(&mut assignment.inner.expr.inner);
            }
            Expr::Binary(binary) => {
                self.resolve_expr(&mut binary.left.inner);
                self.resolve_expr(&mut binary.right.inner);
            }
            Expr::Unary(unary) => self.resolve_expr(&mut unary.expr.inner),
            Expr::Primary(primary) => match &mut primary.inner {
                PrimaryExpr::Literal(_) => {}
                PrimaryExpr::Call(call) => self.resolve_call(&mut call.inner),
                PrimaryExpr::Var(var) => self.resolve_var(&mut var.inner),
                PrimaryExpr::Parens(expr) => self.resolve_expr(&mut expr.inner),
                PrimaryExpr::Alloc(_) => {}
                PrimaryExpr::Loop(loop_expr) => self.resolve_loop(&mut loop_expr.inner),
                PrimaryExpr::If(if_expr) => {
                    for branch in &mut if_expr.inner.branches {
                        self.resolve_expr(&mut branch.condition.inner);
                        self.resolve_block(&mut branch.body.inner);
                    }
                    if let Some(otherwise) = &mut if_expr.inner.otherwise {
                        self.resolve_block(&mut otherwise.inner);
                    }
                }
                PrimaryExpr::Block(block) => self.resolve_block(&mut block.inner),
            },
        }
    }

    fn resolve_call(&mut self, call: &mut CallExpr) {
        for expr in &mut call.args {
            self.resolve_expr(expr);
        }
    }

    fn resolve_block(&mut self, block: &mut BlockExpr) {
        self.scoped(|resolver| {
            block
                .statements
                .iter_mut()
                .for_each(|statement| resolver.resolve_statement(&mut statement.inner))
        });
    }

    // a for-loop's initializer is visible in its condition, increment and body, but not after the loop
    fn resolve_loop(&mut self, loop_expr: &mut LoopExpr) {
        self.scoped(|resolver| {
            if let Some(initial) = &mut loop_expr.initial {
                resolver.resolve_statement(&mut initial.inner);
            }
            if let Some(condition) = &mut loop_expr.condition {
                resolver.resolve_expr(&mut condition.inner);
            }
            if let Some(increment) = &mut loop_expr.increment {
                resolver.resolve_statement(&mut increment.inner);
            }
            resolver.resolve_block(&mut loop_expr.body.inner);
        });
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_resolver.rs"]
mod test;
