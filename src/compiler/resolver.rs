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

use std::cell::Ref;
use std::cell::RefCell;
use std::cell::RefMut;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::hash::Hasher;
use std::ops::Deref;

use typed_arena::Arena;

use crate::ast::BasicType;
use crate::ast::BlockExpr;
use crate::ast::CallExpr;
use crate::ast::DeclarationStatement;
use crate::ast::Expr;
use crate::ast::FnItem;
use crate::ast::IndexExpr;
use crate::ast::LoopExpr;
use crate::ast::ParsedType;
use crate::ast::PrimaryExpr;
use crate::ast::Program;
use crate::ast::ProgramItem;
use crate::ast::Statement;
use crate::ast::VarExpr;
use crate::compiler::CompilerContext;
use crate::compiler::resolver::var_id::VarIdProvider;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct FnType {
    pub arg_types: Vec<Ty>,
    pub ret_ty: Ty,
}

/// The variables declared in one block, or the arguments of a function.
struct Scope<'prev> {
    /// Each variable's id and type, by name.
    vars: HashMap<String, (VarId, Ty)>,
    /// The scope around this one. None for a function's arguments.
    parent: Option<&'prev Scope<'prev>>,
}

/// Gives every declaration a fresh `VarId`, and gives every var the id of the declaration it
/// refers to: the one in the nearest enclosing scope with that name.
pub struct Resolver<'ctx> {
    ctx: CompilerContext<'ctx>,
    /// Gives each declaration its id.
    id_provider: VarIdProvider,
    /// List of function types by function name.
    fn_types: HashMap<String, FnType>,
}

#[derive(Clone, Copy)]
pub struct Ty(&'static ResolvedType);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArrayType {
    pub ty: Ty,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub enum ResolvedType {
    Basic(BasicType),
    Ptr(Ty),
    Slice(Ty),
    Array(ArrayType),
}

#[derive(Default)]
struct TypeCache {
    basic_types: HashMap<BasicType, Ty>,
    ptr_types: HashMap<Ty, Ty>,
    slice_types: HashMap<Ty, Ty>,
    array_types: HashMap<ArrayType, Ty>,
}

pub struct TypeArena {
    type_storage: &'static Arena<ResolvedType>,
    cache: RefCell<TypeCache>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl PartialEq for Ty {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl fmt::Debug for Ty {
    #[inline]
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl Eq for Ty {}

impl Hash for Ty {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self.0, state);
    }
}

impl Deref for Ty {
    type Target = ResolvedType;

    #[inline]
    fn deref(&self) -> &Self::Target {
        self.0
    }
}

impl Ty {
    /// Checks whether this is one of the integer types.
    ///
    /// # Examples
    /// ```ignore
    /// types.basic(BasicType::U32).is_integer(); // true
    /// ```
    pub fn is_integer(self) -> bool {
        matches!(
            *self,
            ResolvedType::Basic(
                BasicType::I8
                    | BasicType::U8
                    | BasicType::I32
                    | BasicType::U32
                    | BasicType::I64
                    | BasicType::U64
            )
        )
    }

    /// Checks whether this is one of the floating-point types.
    ///
    /// # Examples
    /// ```ignore
    /// types.basic(BasicType::F32).is_float(); // true
    /// ```
    pub fn is_float(self) -> bool {
        matches!(*self, ResolvedType::Basic(BasicType::F32 | BasicType::F64))
    }

    /// Checks whether this is an unsigned integer type.
    ///
    /// # Examples
    /// ```ignore
    /// types.basic(BasicType::U32).is_unsigned(); // true
    /// ```
    pub fn is_unsigned(self) -> bool {
        matches!(
            *self,
            ResolvedType::Basic(BasicType::U8 | BasicType::U32 | BasicType::U64)
        )
    }
}

impl TypeArena {
    pub fn new() -> Self {
        Self {
            type_storage: Box::leak(Box::new(Arena::new())),
            cache: RefCell::new(TypeCache {
                basic_types: HashMap::new(),
                ptr_types: HashMap::new(),
                slice_types: HashMap::new(),
                array_types: HashMap::new(),
            }),
        }
    }

    fn cache(&self) -> RefMut<'_, TypeCache> {
        self.cache.borrow_mut()
    }

    fn alloc(&self, ty: ResolvedType) -> Ty {
        Ty(self.type_storage.alloc(ty))
    }

    pub fn basic(&self, ty: BasicType) -> Ty {
        *self
            .cache()
            .basic_types
            .entry(ty)
            .or_insert_with(|| self.alloc(ResolvedType::Basic(ty)))
    }

    pub fn ptr(&self, ty: Ty) -> Ty {
        *self
            .cache()
            .ptr_types
            .entry(ty)
            .or_insert_with(|| self.alloc(ResolvedType::Ptr(ty)))
    }

    pub fn slice(&self, ty: Ty) -> Ty {
        *self
            .cache()
            .slice_types
            .entry(ty)
            .or_insert_with(|| self.alloc(ResolvedType::Slice(ty)))
    }

    pub fn array(&self, ty: Ty, size: u64) -> Ty {
        let ty = ArrayType { ty, size };
        *self
            .cache()
            .array_types
            .entry(ty.clone())
            .or_insert_with(|| self.alloc(ResolvedType::Array(ty)))
    }

    /// Gets the type of an element of an array or slice.
    ///
    /// # Arguments
    /// - `ty`: the type of the array or slice.
    ///
    /// # Returns
    /// The type of the element, or `None` if `ty` isn't an array or slice.
    ///
    /// # Examples
    /// ```ignore
    /// types.element(types.array(byte, 3)); // Some(byte)
    /// ```
    pub fn element(&self, ty: Ty) -> Option<Ty> {
        match &*ty {
            ResolvedType::Array(array) => Some(array.ty),
            ResolvedType::Slice(ty) => Some(*ty),
            _ => None,
        }
    }

    pub fn resolve_type(&self, ty: &ParsedType) -> Ty {
        match ty {
            ParsedType::Basic(ty) => self.basic(*ty),
            ParsedType::Array(crate::ast::ArrayType { ty, size }) => {
                let ty = self.resolve_type(&*ty.inner);
                self.array(ty, *size)
            }
            ParsedType::Slice(ty) => {
                let ty = self.resolve_type(&*&ty.inner);
                self.slice(ty)
            }
            ParsedType::Ptr(ty) => {
                let ty = self.resolve_type(&ty.inner);
                self.ptr(ty)
            }
        }
    }
}

impl<'prev> Scope<'prev> {
    pub fn iter(&self) -> impl Iterator<Item = &Scope<'prev>> {
        std::iter::successors(Some(self), |scope| scope.parent)
    }
}

impl<'ctx> Resolver<'ctx> {
    pub fn resolve(program: &mut Program, ctx: CompilerContext<'ctx>) {
        let mut resolver = Resolver::<'ctx> {
            id_provider: VarIdProvider::new(),
            ctx,
            fn_types: HashMap::new(),
        };
        resolver.resolve_program(program);
    }

    fn resolve_program(&mut self, program: &mut Program) {
        self.fn_types.insert(
            "putchar".to_string(),
            FnType {
                arg_types: vec![self.ctx.type_arena.basic(BasicType::U8)],
                ret_ty: self
                    .ctx
                    .type_arena
                    .basic(BasicType::Void),
            },
        );
        self.fn_types.insert(
            "getchar".to_string(),
            FnType {
                arg_types: vec![],
                ret_ty: self
                    .ctx
                    .type_arena
                    .basic(BasicType::I32),
            },
        );

        for item in &mut program.items {
            match &mut item.inner {
                ProgramItem::Fn(fn_item) => {
                    let arg_types: Vec<_> = fn_item
                        .args
                        .iter()
                        .map(|(_, _, parsed_ty)| {
                            self.ctx
                                .type_arena
                                .resolve_type(&parsed_ty.inner)
                        })
                        .collect();

                    let ret_ty = self
                        .ctx
                        .type_arena
                        .resolve_type(&fn_item.ret_ty.inner);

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
                .insert(
                    arg.0.inner.clone(),
                    (
                        id,
                        self.ctx
                            .type_arena
                            .resolve_type(&arg.2.inner),
                    ),
                )
                .is_some()
            {
                panic!("argument `{}` is declared twice", arg.0.inner);
            }
        }
        self.resolve_block(&mut fn_item.body, &scope);
    }

    fn resolve_statement(&mut self, statement: &mut Statement, scope: &mut Scope<'_>) {
        match statement {
            Statement::Declaration(declaration) => {
                self.resolve_declaration(&mut declaration.inner, scope)
            }
            Statement::Result(result) => self.resolve_expr(&mut result.expr, scope),
            Statement::Expr(expr) => self.resolve_expr(expr, scope),
            Statement::Empty => {}
        }
    }

    fn resolve_declaration(
        &mut self,
        declaration: &mut DeclarationStatement,
        scope: &mut Scope<'_>,
    ) {
        let id = self.id_provider.next_id();

        // the initializer is resolved before the name is declared, so `let i32 x = x` reads the outer `x`
        if let Some(expr) = &mut declaration.expr {
            self.resolve_expr(expr, scope);
        }
        declaration.id = Some(id);

        let name = &declaration.identifier.inner;
        let resolved_ty = self
            .ctx
            .type_arena
            .resolve_type(&declaration.declaration_type.inner);

        if scope
            .vars
            .insert(name.clone(), (id, resolved_ty))
            .is_some()
        {
            panic!("`{name}` is already declared in this scope");
        }
    }

    fn resolve_var(&mut self, var: &mut VarExpr, scope: &Scope<'_>) {
        let name = &var.name.inner;

        let (id, ty) = scope
            .iter()
            .find_map(|scope| scope.vars.get(name).cloned())
            .unwrap_or_else(|| panic!("`{name}` is not declared"));

        var.id = Some(id);
        var.ty = Some(ty);
    }

    fn resolve_expr(&mut self, expr: &mut Expr, scope: &Scope<'_>) {
        match expr {
            Expr::Assignment(assignment) => {
                self.resolve_expr(&mut assignment.inner.assignee, scope);
                self.resolve_expr(&mut assignment.inner.expr, scope);
            }
            Expr::Binary(binary) => {
                self.resolve_expr(&mut binary.left, scope);
                self.resolve_expr(&mut binary.right, scope);
            }
            Expr::Cast(cast) => self.resolve_expr(&mut cast.expr, scope),
            Expr::Unary(unary) => self.resolve_expr(&mut unary.expr, scope),
            Expr::Index(index) => self.resolve_index(&mut index.inner, scope),
            Expr::Primary(primary) => match &mut primary.inner {
                PrimaryExpr::Literal(_) => {}
                PrimaryExpr::Call(call) => self.resolve_call(&mut call.inner, scope),
                PrimaryExpr::Var(var) => self.resolve_var(&mut var.inner, scope),
                PrimaryExpr::Parens(expr) => self.resolve_expr(&mut expr.inner, scope),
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

    fn resolve_index(&mut self, index: &mut IndexExpr, scope: &Scope<'_>) {
        self.resolve_expr(&mut index.base.inner, scope);
        self.resolve_expr(&mut index.index, scope);
    }

    fn resolve_call(&mut self, call: &mut CallExpr, scope: &Scope<'_>) {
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

    fn resolve_block(&mut self, block: &mut BlockExpr, scope: &Scope<'_>) {
        let mut block_scope = Scope { vars: HashMap::new(), parent: Some(scope) };
        block
            .statements
            .iter_mut()
            .for_each(|statement| self.resolve_statement(&mut statement.inner, &mut block_scope));
    }

    fn resolve_loop(&mut self, loop_expr: &mut LoopExpr, scope: &Scope<'_>) {
        if let Some(condition) = &mut loop_expr.condition {
            self.resolve_expr(condition, scope);
        }
        self.resolve_block(&mut loop_expr.body.inner, scope);

        if let Some(else_block) = &mut loop_expr.otherwise {
            self.resolve_block(else_block, scope);
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_resolver.rs"]
mod test;
