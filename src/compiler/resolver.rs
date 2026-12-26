// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Links each variable to its declaration through corresponding `VarId`s.
// Also links function calls to their definitions.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

mod var_id {
    /// A variable's id, unique within the program, given by the resolver.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct VarId(u32);

    pub struct VarIdProvider {
        next_id: u32,
    }

    impl VarIdProvider {
        pub fn new() -> Self {
            Self { next_id: 0 }
        }

        pub fn next_id(&mut self) -> VarId {
            let result = VarId(self.next_id);
            self.next_id += 1;
            result
        }
    }
}

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

pub use var_id::VarId;

use std::collections::HashMap;

use crate::ast::BlockExpr;
use crate::ast::CallExpr;
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::FnItem;
use crate::ast::LoopExpr;
use crate::ast::ParsedType;
use crate::ast::ParsedTypeEnum;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::Statement;
use crate::ast::VarExpr;
use crate::compiler::resolver::var_id::VarIdProvider;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct FnType {
    pub arg_types: Vec<ResolvedType>,
    pub ret_ty: ResolvedType,
}

/// The variables declared in one block, or the arguments of a function.
struct Scope<'prev> {
    /// Each variable's id and type, by name.
    vars: HashMap<String, (VarId, ResolvedType)>,
    /// The scope around this one. None for a function's arguments.
    parent: Option<&'prev Scope<'prev>>,
}

/// Gives every declaration a fresh `VarId`, and gives every var the id of the declaration it
/// refers to: the one in the nearest enclosing scope with that name.
pub struct Resolver {
    /// Gives each declaration its id.
    id_provider: VarIdProvider,
    /// List of function types by function name.
    fn_types: HashMap<String, FnType>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedTypeEnum {
    Integer,
    Double,
    Boolean,
    Char,
    Void,
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedType {
    pub base_ty: ResolvedTypeEnum,
    pub ptr_levels: u32,
    pub is_lvalue: bool,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl From<ResolvedTypeEnum> for ResolvedType {
    fn from(value: ResolvedTypeEnum) -> Self {
        Self { base_ty: value, ptr_levels: 0, is_lvalue: false }
    }
}

impl From<ParsedTypeEnum> for ResolvedTypeEnum {
    fn from(value: ParsedTypeEnum) -> Self {
        match value {
            ParsedTypeEnum::Integer => Self::Integer,
            ParsedTypeEnum::Double => Self::Double,
            ParsedTypeEnum::Boolean => Self::Boolean,
            ParsedTypeEnum::Char => Self::Char,
            ParsedTypeEnum::Void => Self::Void,
        }
    }
}

impl From<ParsedType> for ResolvedType {
    fn from(value: ParsedType) -> Self {
        Self {
            base_ty: value.parsed_type.inner.into(),
            ptr_levels: value.pointer_levels,
            is_lvalue: false,
        }
    }
}

impl ResolvedType {
    /// The type of a computed or copied value, which has no address to assign to.
    pub fn as_rvalue(self) -> Self {
        Self { is_lvalue: false, ..self }
    }
}

impl PartialEq for ResolvedType {
    fn eq(&self, other: &Self) -> bool {
        self.base_ty == other.base_ty && self.ptr_levels == other.ptr_levels
    }
}
impl Eq for ResolvedType {}

impl<'prev> Scope<'prev> {
    pub fn iter(&self) -> impl Iterator<Item = &Scope<'prev>> {
        std::iter::successors(Some(self), |scope| scope.parent)
    }
}

impl Resolver {
    pub fn resolve(program: &mut Program) {
        let mut resolver = Self { id_provider: VarIdProvider::new(), fn_types: HashMap::new() };
        resolver.resolve_program(program);
    }

    fn resolve_program(&mut self, program: &mut Program) {
        self.fn_types.insert(
            "putchar".to_string(),
            FnType {
                arg_types: vec![ResolvedTypeEnum::Char.into()],
                ret_ty: ResolvedTypeEnum::Void.into(),
            },
        );

        for item in &mut program.items {
            match &mut item.inner {
                ProgramItem::Fn(fn_item) => {
                    let arg_types: Vec<ResolvedType> = fn_item
                        .args
                        .iter()
                        .map(|(_, _, parsed_ty)| parsed_ty.inner.into())
                        .collect();

                    let ret_ty = fn_item.ret_ty.inner.into();

                    if self
                        .fn_types
                        .insert(fn_item.name.inner.clone(), FnType { arg_types, ret_ty })
                        .is_some()
                    {
                        panic!("Function {} is defined twice", fn_item.name.inner)
                    }
                }
            }
        }

        for item in &mut program.items {
            match &mut item.inner {
                ProgramItem::Fn(fn_item) => self.resolve_fn_item(fn_item),
            }
        }
    }

    fn resolve_fn_item(&mut self, fn_item: &mut FnItem) {
        // all args share one scope around the body (which is a scope of its own, so it can shadow them)
        let mut scope = Scope { vars: HashMap::new(), parent: None };
        for arg in &mut fn_item.args {
            let id = self.id_provider.next_id();
            arg.1 = Some(id);
            if scope
                .vars
                .insert(arg.0.inner.clone(), (id, arg.2.inner.into()))
                .is_some()
            {
                panic!("argument `{}` is declared twice", arg.0.inner);
            }
        }
        self.resolve_block(&mut fn_item.body, &scope);
    }

    fn resolve_statement(&mut self, statement: &mut Statement, scope: &mut Scope) {
        match statement {
            Statement::Declaration(declaration) => {
                self.resolve_declaration(&mut declaration.inner, scope)
            }
            Statement::Result(result) => self.resolve_expr(&mut result.expr, scope),
            Statement::Expr(expr) => self.resolve_expr(expr, scope),
            Statement::Empty => {}
        }
    }

    fn resolve_declaration(&mut self, declaration: &mut DeclarationStatement, scope: &mut Scope) {
        let id = self.id_provider.next_id();

        // the initializer is resolved before the name is declared, so `let int x = x` reads the outer `x`
        if let Some(expr) = &mut declaration.expr {
            self.resolve_expr(expr, scope);
        }
        declaration.id = Some(id);

        let name = &declaration.identifier.inner;
        if scope
            .vars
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

    fn resolve_var(&mut self, var: &mut VarExpr, scope: &Scope) {
        let name = &var.name.inner;

        let (id, mut ty) = scope
            .iter()
            .find_map(|scope| scope.vars.get(name).cloned())
            .unwrap_or_else(|| panic!("`{name}` is not declared"));

        ty.is_lvalue = true;

        var.id = Some(id);
        var.ty = Some(ty);
    }

    fn resolve_expr(&mut self, expr: &mut Expr, scope: &Scope) {
        match expr {
            Expr::Assignment(assignment) => {
                self.resolve_expr(&mut assignment.inner.assignee, scope);
                self.resolve_expr(&mut assignment.inner.expr, scope);
            }
            Expr::Binary(binary) => {
                self.resolve_expr(&mut binary.left, scope);
                self.resolve_expr(&mut binary.right, scope);
            }
            Expr::Unary(unary) => self.resolve_expr(&mut unary.expr, scope),
            Expr::Primary(primary) => match &mut primary.inner {
                PrimaryExpr::Literal(_) => {}
                PrimaryExpr::Call(call) => self.resolve_call(&mut call.inner, scope),
                PrimaryExpr::Var(var) => self.resolve_var(&mut var.inner, scope),
                PrimaryExpr::Parens(expr) => self.resolve_expr(&mut expr.inner, scope),
                PrimaryExpr::Alloc(_) => {}
                PrimaryExpr::Loop(loop_expr) => self.resolve_loop(&mut loop_expr.inner, scope),
                PrimaryExpr::If(if_expr) => {
                    for branch in &mut if_expr.inner.branches {
                        self.resolve_expr(&mut branch.condition, scope);
                        self.resolve_block(&mut branch.body.inner, scope);
                    }
                    if let Some(otherwise) = &mut if_expr.inner.otherwise {
                        self.resolve_block(&mut otherwise.inner, scope);
                    }
                }
                PrimaryExpr::Block(block) => self.resolve_block(&mut block.inner, scope),
            },
        }
    }

    fn resolve_call(&mut self, call: &mut CallExpr, scope: &Scope) {
        if let Some(fn_type) = self.fn_types.get(&call.fn_name.inner) {
            call.fn_ty = Some(fn_type.clone())
        } else {
            panic!(
                "Attempted to call fn {} that doesn't exist",
                call.fn_name.inner
            );
        }

        for expr in &mut call.args {
            self.resolve_expr(expr, scope);
        }
    }

    fn resolve_block(&mut self, block: &mut BlockExpr, scope: &Scope) {
        let mut block_scope = Scope { vars: HashMap::new(), parent: Some(scope) };
        block
            .statements
            .iter_mut()
            .for_each(|statement| self.resolve_statement(&mut statement.inner, &mut block_scope));
    }

    fn resolve_loop(&mut self, loop_expr: &mut LoopExpr, scope: &Scope) {
        if let Some(condition) = &mut loop_expr.condition {
            self.resolve_expr(condition, scope);
        }
        self.resolve_block(&mut loop_expr.body.inner, scope);
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_resolver.rs"]
mod test;
