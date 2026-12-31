// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Lowers the AST to the HIR in one pass: links each variable to its declaration through a `VarId`,
// checks types, and makes the difference between lvalues and rvalues explicit.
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

use chumsky::span::SimpleSpan;
use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;
use chumsky::util::Maybe;

use crate::ast;
use crate::ast::BasicType;
use crate::ast::BinaryOperator;
use crate::ast::Expr;
use crate::ast::Literal;
use crate::ast::PrimaryExpr;
use crate::ast::ProgramItem;
use crate::ast::UnaryOperator;
use crate::compiler::CompilerContext;
use crate::compiler::types::ResolvedType;
use crate::compiler::types::Ty;
use crate::diagnostic::Diagnostic;
use crate::hir;
use crate::hir::LValue;
use crate::hir::LValueKind;
use crate::hir::RValue;
use crate::hir::RValueKind;
use crate::hir::hir_resolver::var_id::VarIdProvider;
use crate::lexer::FloatSuffix;
use crate::lexer::IntSuffix;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// A type that may be unknown
#[derive(Debug, Clone, Copy)]
enum MaybeTy {
    Known(Ty),
    Unknown,
}

/// Lowers a program to HIR, and panics on a name or type error.
///
/// Every declaration gets a fresh `VarId`, and every var gets the id of the declaration it refers to: the
/// one in the nearest enclosing scope with that name.
///
/// A block's type is the type of the `result`s that exit it (all must agree), or Void if none do.
///
/// The HIR has no block, `if` or loop lvalues. Where one has to be an lvalue, its `result`s yield
/// addresses instead, and the whole expression is dereferenced: `{ result x; } = y` becomes
/// `*{ result &x; } = y`.
pub struct HirResolver<'ctx> {
    diagnostics: Vec<Diagnostic>,
    ctx: CompilerContext<'ctx>,
    /// Gives each declaration its id.
    id_provider: VarIdProvider,
    /// List of function types by function name.
    fn_types: HashMap<String, FnType>,
    /// The type each block `result` can exit yields so far, innermost last, and whether it has to be an lvalue.
    /// The type is None until a `result` exits it, and is never the type of the lvalue's address.
    block_stack: Vec<(Option<MaybeTy>, bool)>,
}

/// The type of a function.
#[derive(Debug, Clone)]
pub struct FnType {
    pub arg_types: Vec<Ty>,
    pub ret_ty: Ty,
}

/// The variables declared in one block, or the arguments of a function.
struct Scope<'prev> {
    /// Variables in a poisoned scope will resolve if they can be found,
    /// but will not produce `variable not found` errors
    poisoned: bool,
    /// Each variable's id and type, by name.
    vars: HashMap<String, (VarId, Option<Ty>)>,
    /// The scope around this one. None for a function's arguments.
    parent: Option<&'prev Scope<'prev>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl MaybeTy {
    /// Converts to an `Option`, so that `?` can be used on it.
    ///
    /// # Returns
    /// The type, or `None` if it is unknown.
    fn known(self) -> Option<Ty> {
        match self {
            MaybeTy::Known(ty) => Some(ty),
            MaybeTy::Unknown => None,
        }
    }
}

impl PartialEq for MaybeTy {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (MaybeTy::Unknown, MaybeTy::Unknown) => true,
            (MaybeTy::Unknown, MaybeTy::Known(_)) => true,
            (MaybeTy::Known(_), MaybeTy::Unknown) => true,
            (MaybeTy::Known(ty), MaybeTy::Known(other_ty)) => ty == other_ty,
        }
    }
}

impl<'prev> Scope<'prev> {
    /// Iterates over this scope and the ones around it, innermost first.
    fn iter(&self) -> impl Iterator<Item = &Scope<'prev>> {
        std::iter::successors(Some(self), |scope| scope.parent)
    }
}

impl<'ctx> HirResolver<'ctx> {
    /// Resolves and type checks a program.
    ///
    /// # Arguments
    /// - `program`: the parsed program.
    /// - `ctx`: where the types are stored.
    ///
    /// # Returns
    /// The program's HIR.
    ///
    /// # Panics
    /// If the program has a name or type error.
    ///
    /// # Examples
    /// ```ignore
    /// let hir = HirResolver::resolve(program, CompilerContext::leak());
    /// ```
    pub fn resolve(
        program: ast::Program,
        ctx: CompilerContext<'ctx>,
    ) -> Result<hir::Program, Vec<Diagnostic>> {
        let mut resolver = HirResolver::<'ctx> {
            diagnostics: vec![],
            ctx,
            id_provider: VarIdProvider::new(),
            fn_types: HashMap::new(),
            block_stack: vec![],
        };

        resolver
            .resolve_program(program)
            .ok_or(resolver.diagnostics)
    }

    /// Resolves a program: first the type of every function, so that calls can come before definitions,
    /// then the functions themselves.
    ///
    /// # Arguments
    /// - `program`: the program.
    ///
    /// # Panics
    /// If a function is defined twice, or an item has an error.
    fn resolve_program(&mut self, program: ast::Program) -> Option<hir::Program> {
        let types = self.ctx.type_arena;
        self.fn_types.insert(
            "putchar".to_string(),
            FnType {
                arg_types: vec![types.basic(BasicType::U8)],
                ret_ty: types.basic(BasicType::Void),
            },
        );
        self.fn_types.insert(
            "getchar".to_string(),
            FnType { arg_types: vec![], ret_ty: types.basic(BasicType::I32) },
        );

        for item in &program.items {
            match &item.inner {
                ProgramItem::Fn(fn_item) => {
                    let arg_types = fn_item
                        .args
                        .iter()
                        .map(|(_, parsed_ty)| types.resolve_type(&parsed_ty.inner))
                        .collect();
                    let ret_ty = types.resolve_type(&fn_item.ret_ty.inner);

                    if self
                        .fn_types
                        .insert(fn_item.name.inner.clone(), FnType { arg_types, ret_ty })
                        .is_some()
                    {
                        panic!("Function {} is defined twice", fn_item.name.inner)
                    }
                }
                ProgramItem::Error => panic!("cannot resolve an item that didn't parse"),
            }
        }

        Some(hir::Program {
            items: program
                .items
                .into_iter()
                .map(|item| self.resolve_item(item))
                .collect::<Option<Vec<_>>>()?,
        })
    }

    /// Resolves a top-level item.
    ///
    /// # Arguments
    /// - `item`: the item.
    ///
    /// # Panics
    /// If the item didn't parse, or has an error.
    fn resolve_item(
        &mut self,
        item: SimpleSpanned<ast::ProgramItem, Position>,
    ) -> Option<SimpleSpanned<hir::ProgramItem, Position>> {
        Some(Spanned {
            inner: match item.inner {
                ProgramItem::Fn(fn_item) => hir::ProgramItem::Fn(self.resolve_fn(fn_item)?),
                ProgramItem::Error => panic!("cannot resolve an item that didn't parse"),
            },
            span: item.span,
        })
    }

    /// Resolves a function definition.
    ///
    /// # Arguments
    /// - `fn_item`: the function.
    ///
    /// # Panics
    /// If two arguments have the same name, the body's type is not the return type, or the body has an
    /// error.
    fn resolve_fn(
        &mut self,
        fn_item: SimpleSpanned<ast::FnItem, Position>,
    ) -> Option<SimpleSpanned<hir::FnItem, Position>> {
        let span = fn_item.span;
        let fn_item = fn_item.inner;

        // all args share one scope around the body (which is a scope of its own, so it can shadow them)
        let mut scope = Scope { poisoned: false, vars: HashMap::new(), parent: None };
        let mut args = vec![];
        for (name, parsed_ty) in fn_item.args {
            let id = self.id_provider.next_id();
            let ty = self.resolve_type(parsed_ty);
            if scope
                .vars
                .insert(name.inner.clone(), (id, Some(ty.inner)))
                .is_some()
            {
                panic!("argument `{}` is declared twice", name.inner);
            }
            args.push((name, ty, id));
        }

        let ret_ty = self.resolve_type(fn_item.ret_ty);
        let (body, body_ty) = match self.resolve_block(fn_item.body, &scope, false, false) {
            Some((body, body_ty)) => (Some(body), MaybeTy::Known(body_ty)),
            None => (None, MaybeTy::Unknown),
        };

        if body_ty != MaybeTy::Known(ret_ty.inner) {
            panic!(
                "Function block type {:?} doesn't match its return type {:?}",
                body_ty, ret_ty.inner
            );
        }

        Some(Spanned {
            inner: hir::FnItem { name: fn_item.name, args, ret_ty, body: body? },
            span,
        })
    }

    /// Resolves a type, keeping its span.
    ///
    /// # Arguments
    /// - `ty`: the type as written.
    fn resolve_type(
        &self,
        ty: SimpleSpanned<ast::ParsedType, Position>,
    ) -> SimpleSpanned<Ty, Position> {
        Spanned {
            inner: self
                .ctx
                .type_arena
                .resolve_type(&ty.inner),
            span: ty.span,
        }
    }

    /// Resolves a statement, other than the `result` that ends a block.
    ///
    /// # Arguments
    /// - `statement`: the statement.
    /// - `scope`: the scope of the block it is in, which a declaration is added to.
    ///
    /// # Returns
    /// The statement, or `None` if it is empty.
    ///
    /// # Panics
    /// If the statement is a `result`, didn't parse, or has an error.
    fn resolve_statement(
        &mut self,
        statement: SimpleSpanned<ast::Statement, Position>,
        scope: &mut Scope<'_>,
    ) -> Option<SimpleSpanned<hir::Statement, Position>> {
        let inner = match statement.inner {
            ast::Statement::Declaration(declaration) => {
                hir::Statement::Declaration(self.resolve_declaration(declaration, scope)?)
            }
            ast::Statement::Expr(expr) => {
                let expr = Spanned { inner: Box::new(expr.inner), span: expr.span };
                hir::Statement::Expr(self.resolve_rvalue(expr, scope)?)
            }
            ast::Statement::Result(_) => {
                panic!("`result` must be the last statement in its block")
            }
            ast::Statement::Empty => return None,
            ast::Statement::Error => panic!("cannot resolve a statement that didn't parse"),
        };
        Some(Spanned { inner, span: statement.span })
    }

    /// Resolves a declaration, and adds the variable to the scope.
    ///
    /// # Arguments
    /// - `declaration`: the declaration.
    /// - `scope`: the scope of the block it is in.
    ///
    /// # Panics
    /// If the scope already has a variable with that name, or the initializer has an error or a different
    /// type.
    fn resolve_declaration(
        &mut self,
        declaration: SimpleSpanned<ast::DeclarationStatement, Position>,
        scope: &mut Scope<'_>,
    ) -> Option<SimpleSpanned<hir::DeclarationStatement, Position>> {
        let span = declaration.span;
        let declaration = declaration.inner;

        let id = self.id_provider.next_id();
        let declaration_type = self.resolve_type(declaration.declaration_type);

        // the initializer is resolved before the name is declared, so `let i32 x = x` reads the outer `x`
        let expr = declaration.expr.map(|expr| {
            let expr = self.resolve_rvalue(expr, scope)?;
            if declaration_type.inner != expr.inner.ty {
                panic!(
                    "Declaration type {:?} is not the same as initialization type {:?}",
                    declaration_type.inner, expr.inner.ty
                );
            }
            Some(Spanned { inner: *expr.inner, span: expr.span })
        });

        let name = &declaration.identifier.inner;
        if scope
            .vars
            .insert(name.clone(), (id, Some(declaration_type.inner)))
            .is_some()
        {
            panic!("`{name}` is already declared in this scope");
        }

        Some(Spanned {
            inner: hir::DeclarationStatement {
                identifier: declaration.identifier,
                declaration_type,
                expr: expr?,
                id,
            },
            span,
        })
    }

    /// Resolves a `result`, and records its type for the block it exits.
    ///
    /// # Arguments
    /// - `result`: the `result`.
    /// - `scope`: the scope of the block it is in.
    ///
    /// # Returns
    /// The `result`. It yields the address of its value if the block it exits has to be an lvalue.
    ///
    /// # Panics
    /// If there is no block to exit, an earlier `result` for the same block has a different type, or the
    /// value has an error.
    fn resolve_result(
        &mut self,
        result: SimpleSpanned<ast::ResultStatement, Position>,
        scope: &Scope<'_>,
    ) -> Option<SimpleSpanned<hir::ResultStatement, Position>> {
        let span = result.span;
        let ast::ResultStatement { depth, expr } = result.inner;

        let index = self
            .block_stack
            .len()
            .checked_sub(depth + 1)
            .unwrap_or_else(|| panic!("result{} has no block to exit", "!".repeat(depth)));

        let (_, require_lvalue) = self.block_stack[index];

        let typed_result = if require_lvalue {
            let lvalue = self.resolve_lvalue(expr, scope);
            lvalue.map(|lvalue| {
                let (span, ty) = (lvalue.span, lvalue.inner.ty);
                let address = Box::new(self.address_of(lvalue));
                (Spanned { inner: address, span }, ty)
            })
        } else {
            let rvalue = self.resolve_rvalue(expr, scope);
            rvalue.map(|rvalue| {
                let ty = rvalue.inner.ty;
                (rvalue, ty)
            })
        };

        let (expr, ty) = match typed_result {
            Some((expr, ty)) => (Some(expr), MaybeTy::Known(ty)),
            None => (None, MaybeTy::Unknown),
        };

        match &self.block_stack[index].0 {
            None => {
                self.block_stack[index].0 = Some(ty);
            }
            Some(earlier) => {
                if *earlier != ty {
                    panic!(
                        "this result yields {ty:?}, but an earlier result for the same block yields {earlier:?}",
                    )
                }
            }
        }

        Some(Spanned { inner: hir::ResultStatement { depth, expr: expr? }, span })
    }

    /// Resolves an expression whose value is used. An lvalue is loaded from.
    ///
    /// # Arguments
    /// - `expr`: the expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The value, or `None` if a variable in the expression is not declared.
    ///
    /// # Panics
    /// If the expression has an error.
    fn resolve_rvalue(
        &mut self,
        expr: SimpleSpanned<Box<Expr>, Position>,
        scope: &Scope<'_>,
    ) -> Option<SimpleSpanned<Box<RValue>, Position>> {
        let span = expr.span;
        let rvalue = match *expr.inner {
            expr @ (Expr::Assignment(_) | Expr::Deref(_) | Expr::Index(_)) => {
                self.resolve_load(Spanned { inner: Box::new(expr), span }, scope)?
            }
            Expr::Binary(binary) => self.resolve_binary(binary, scope)?,
            Expr::Unary(unary) => self.resolve_unary(unary, scope)?,
            Expr::AddressOf(expr) => {
                let lvalue = self.resolve_lvalue(expr, scope)?;
                self.address_of(lvalue)
            }
            Expr::Cast(cast) => self.resolve_cast(cast, scope)?,
            Expr::Primary(primary) => match primary.inner {
                PrimaryExpr::Literal(literal) => self.resolve_literal(literal.inner, false),
                PrimaryExpr::Call(call) => self.resolve_call(call, scope)?,
                var @ PrimaryExpr::Var(_) => {
                    let var = Expr::Primary(Spanned { inner: var, span: primary.span });
                    self.resolve_load(Spanned { inner: Box::new(var), span }, scope)?
                }
                PrimaryExpr::Parens(expr) => {
                    return self.resolve_rvalue(Spanned { inner: expr.inner, span }, scope);
                }
                PrimaryExpr::Loop(loop_expr) => self.resolve_loop(loop_expr, scope, false)?,
                PrimaryExpr::If(if_expr) => self.resolve_if(if_expr, scope, false)?,
                PrimaryExpr::Block(block) => self.resolve_block_expr(block, scope, false)?,
            },
        };
        Some(Spanned { inner: Box::new(rvalue), span })
    }

    /// Resolves an expression that has to be an lvalue.
    ///
    /// # Arguments
    /// - `expr`: the expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The lvalue, or `None` if a variable in the expression is not declared.
    ///
    /// # Panics
    /// If the expression is not an lvalue, or has an error.
    fn resolve_lvalue(
        &mut self,
        expr: SimpleSpanned<Box<Expr>, Position>,
        scope: &Scope<'_>,
    ) -> Option<SimpleSpanned<Box<LValue>, Position>> {
        let span = expr.span;
        let lvalue = match *expr.inner {
            Expr::Assignment(assignment) => self.resolve_assignment(assignment, scope)?,
            Expr::Binary(_) => panic!("Binary expression cannot be an lvalue"),
            Expr::Unary(_) | Expr::AddressOf(_) => {
                panic!("non-deref unary expression cannot be an lvalue")
            }
            Expr::Deref(expr) => {
                let pointer = self.resolve_rvalue(expr, scope)?;
                Self::deref(*pointer.inner, pointer.span)
            }
            Expr::Index(index) => self.resolve_index(index, scope)?,
            Expr::Cast(_) => panic!("Cast expression cannot be an lvalue"),
            Expr::Primary(primary) => match primary.inner {
                PrimaryExpr::Literal(_) => panic!("Literal expression cannot be an lvalue"),
                PrimaryExpr::Call(_) => panic!("Call expression cannot be an lvalue"),
                PrimaryExpr::Var(var) => self.resolve_var(var, scope)?,
                PrimaryExpr::Parens(expr) => {
                    return self.resolve_lvalue(Spanned { inner: expr.inner, span }, scope);
                }
                PrimaryExpr::Loop(loop_expr) => {
                    Self::deref(self.resolve_loop(loop_expr, scope, true)?, span)
                }
                PrimaryExpr::If(if_expr) => {
                    Self::deref(self.resolve_if(if_expr, scope, true)?, span)
                }
                PrimaryExpr::Block(block) => {
                    Self::deref(self.resolve_block_expr(block, scope, true)?, span)
                }
            },
        };
        Some(Spanned { inner: Box::new(lvalue), span })
    }

    /// Resolves an lvalue, and loads its value.
    ///
    /// # Arguments
    /// - `expr`: the lvalue.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The load, or `None` if a variable in the expression is not declared.
    ///
    /// # Panics
    /// If the expression is not an lvalue, or has an error.
    fn resolve_load(
        &mut self,
        expr: SimpleSpanned<Box<Expr>, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let lvalue = self.resolve_lvalue(expr, scope)?;
        Some(RValue { ty: lvalue.inner.ty, kind: RValueKind::Load(lvalue) })
    }

    /// Takes the address of an lvalue.
    ///
    /// # Arguments
    /// - `lvalue`: the lvalue.
    fn address_of(&self, lvalue: SimpleSpanned<Box<LValue>, Position>) -> RValue {
        RValue {
            ty: self.ctx.type_arena.ptr(lvalue.inner.ty),
            kind: RValueKind::AddressOf(lvalue),
        }
    }

    /// Dereferences a pointer.
    ///
    /// # Arguments
    /// - `pointer`: the pointer.
    /// - `span`: the pointer's span.
    ///
    /// # Panics
    /// If `pointer` is not a pointer.
    fn deref(pointer: RValue, span: SimpleSpan<Position>) -> LValue {
        let ResolvedType::Ptr(ty) = *pointer.ty else {
            panic!("deref but not a pointer");
        };
        LValue {
            kind: LValueKind::Deref(Box::new(Spanned { inner: pointer, span })),
            ty,
        }
    }

    /// Links a variable to its declaration.
    ///
    /// # Arguments
    /// - `var`: the variable.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The variable, or `None` if it is not declared.
    fn resolve_var(
        &mut self,
        var: SimpleSpanned<ast::VarExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let name = var.inner.name;

        let resolved = scope
            .iter()
            .find_map(|scope| scope.vars.get(&name.inner).copied());

        match resolved {
            Some((id, ty)) => Some(LValue {
                kind: LValueKind::Var(Spanned { inner: hir::VarExpr { name, id }, span: var.span }),
                ty: ty?,
            }),
            None => {
                if !scope.poisoned {
                    self.diagnostics.push(Diagnostic {
                        message: format!("cannot find variable {}", name.inner).to_string(),
                        span: name.span,
                    });
                }
                None
            }
        }
    }

    /// Resolves an index expression.
    ///
    /// # Arguments
    /// - `index`: the index expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The element, or `None` if a variable in the base or the index is not declared.
    ///
    /// # Panics
    /// If the base is not an array or slice lvalue, the index is not an integer, or either has an error.
    fn resolve_index(
        &mut self,
        index: SimpleSpanned<ast::IndexExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let span = index.span;
        let base = self.resolve_lvalue(index.inner.base, scope);
        let index = self.resolve_rvalue(index.inner.index, scope);
        let (base, index) = (base?, index?);

        let element_ty = self
            .ctx
            .type_arena
            .element(base.inner.ty)
            .unwrap_or_else(|| panic!("Can only array or slice types"));

        if !index.inner.ty.is_integer() {
            panic!("Can only index with integer type");
        }

        Some(LValue {
            kind: LValueKind::Index(Spanned { inner: hir::IndexExpr { base, index }, span }),
            ty: element_ty,
        })
    }

    /// Resolves an assignment. It is an lvalue: the place assigned to.
    ///
    /// # Arguments
    /// - `assignment`: the assignment.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The assignment, or `None` if a variable in either side is not declared.
    ///
    /// # Panics
    /// If the assignee is not an lvalue, the two sides have different types, or either has an error.
    fn resolve_assignment(
        &mut self,
        assignment: SimpleSpanned<ast::AssignmentExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<LValue> {
        let span = assignment.span;
        let assignee = self.resolve_lvalue(assignment.inner.assignee, scope);
        let expr = self.resolve_rvalue(assignment.inner.expr, scope);
        let (assignee, expr) = (assignee?, expr?);

        let ty = expr.inner.ty;
        if ty != assignee.inner.ty {
            panic!(
                "Assignee type {:?} is not the same as assignment type {:?}",
                assignee.inner.ty, ty
            );
        }

        Some(LValue {
            kind: LValueKind::Assign(Spanned {
                inner: hir::AssignmentExpr { assignee, expr },
                span,
            }),
            ty,
        })
    }

    /// Resolves a cast.
    ///
    /// # Arguments
    /// - `cast`: the cast.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The cast, or `None` if a variable in the value is not declared.
    ///
    /// # Panics
    /// If the value can't be cast to the type, or has an error.
    fn resolve_cast(
        &mut self,
        cast: SimpleSpanned<ast::CastExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = cast.span;
        let cast_ty = self.resolve_type(cast.inner.cast_ty);
        let expr = self.resolve_rvalue(cast.inner.expr, scope)?;
        Self::check_cast(expr.inner.ty, cast_ty.inner);

        Some(RValue {
            ty: cast_ty.inner,
            kind: RValueKind::Cast(Spanned { inner: hir::CastExpr { expr, cast_ty }, span }),
        })
    }

    /// Checks that a type can be cast to another: a number to a number, an integer to a pointer or back, or
    /// a pointer to an array to a pointer to a slice of the same elements.
    ///
    /// # Arguments
    /// - `expr_ty`: the type to cast from.
    /// - `cast_ty`: the type to cast to.
    ///
    /// # Panics
    /// If the cast is not allowed.
    fn check_cast(expr_ty: Ty, cast_ty: Ty) {
        let is_number = |ty: Ty| ty.is_integer() || ty.is_float();
        let is_address = match (&*expr_ty, &*cast_ty) {
            (_, ResolvedType::Ptr(_)) if expr_ty.is_integer() => true,
            (ResolvedType::Ptr(_), _) if cast_ty.is_integer() => true,
            _ => false,
        };
        if is_address || (is_number(expr_ty) && is_number(cast_ty)) {
            return;
        }

        let expr_base_ty = if let ResolvedType::Ptr(ty) = *expr_ty
            && let ResolvedType::Array(ty) = &*ty
        {
            ty.ty
        } else {
            panic!("Can only cast from pointer to array type");
        };

        let cast_base_ty = if let ResolvedType::Ptr(ty) = *cast_ty
            && let ResolvedType::Slice(ty) = *ty
        {
            ty
        } else {
            panic!("Can only cast to pointer to slice type");
        };

        if expr_base_ty != cast_base_ty {
            panic!("Array-to-slice cast base types do not match");
        }
    }

    /// Resolves a call.
    ///
    /// # Arguments
    /// - `call`: the call.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The call, or `None` if a variable in an argument is not declared.
    ///
    /// # Panics
    /// If the function doesn't exist, the number or types of the arguments are wrong, or an argument has an
    /// error.
    fn resolve_call(
        &mut self,
        call: SimpleSpanned<ast::CallExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = call.span;
        let ast::CallExpr { fn_name, args } = call.inner;

        let Some(fn_type) = self
            .fn_types
            .get(&fn_name.inner)
            .cloned()
        else {
            panic!("Attempted to call fn {} that doesn't exist", fn_name.inner);
        };

        if args.len() != fn_type.arg_types.len() {
            panic!(
                "Called function that takes {} arguments with {} arguments.",
                fn_type.arg_types.len(),
                args.len()
            )
        }

        let args: Vec<_> = args
            .into_iter()
            .zip(fn_type.arg_types)
            .map(|(arg, arg_ty)| {
                let arg = self.resolve_rvalue(arg, scope)?;
                if arg.inner.ty != arg_ty {
                    panic!("Call arg mismatch!");
                }
                Some(arg)
            })
            .collect();
        let args = args
            .into_iter()
            .collect::<Option<Vec<_>>>()?;

        Some(RValue {
            kind: RValueKind::Call(Spanned { inner: hir::CallExpr { fn_name, args }, span }),
            ty: fn_type.ret_ty,
        })
    }

    /// Resolves a binary expression.
    ///
    /// # Arguments
    /// - `binary`: the binary expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The expression, or `None` if a variable in either operand is not declared.
    ///
    /// # Panics
    /// If the operator does not take the operands' types, they have different types, or either has an
    /// error.
    fn resolve_binary(
        &mut self,
        binary: SimpleSpanned<ast::BinaryExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = binary.span;
        let ast::BinaryExpr { left, operator, right } = binary.inner;

        let left = self.resolve_rvalue(left, scope);
        let right = self.resolve_rvalue(right, scope);
        let (left, right) = (left?, right?);
        let ty = self.check_binary(operator.inner, left.inner.ty, right.inner.ty);

        Some(RValue {
            kind: RValueKind::Binary(Spanned {
                inner: hir::BinaryExpr { left, operator, right },
                span,
            }),
            ty,
        })
    }

    /// Checks the operand types of a binary operator.
    ///
    /// # Arguments
    /// - `operator`: the operator.
    /// - `left`: the type of the left operand.
    /// - `right`: the type of the right operand.
    ///
    /// # Returns
    /// The type the operator yields.
    ///
    /// # Panics
    /// If the operator does not take `left`, or `right` is a different type.
    fn check_binary(&self, operator: BinaryOperator, left: Ty, right: Ty) -> Ty {
        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        use BinaryOperator::*;
        let (allowed, compares) = match operator {
            Plus | Minus | Times | Divide | Modulo => (left.is_integer() || left.is_float(), false),
            BitwiseAnd | BitwiseOr | BitwiseXor => (left.is_integer() || left == bool_ty, false),
            LeftShift | RightShift => (left.is_integer(), false),
            And | Or => (left == bool_ty, false),
            Less | LessEqual | Greater | GreaterEqual => {
                (left.is_integer() || left.is_float(), true)
            }
            Equal | NotEqual => (
                left.is_integer() || left.is_float() || left == bool_ty,
                true,
            ),
        };

        if !allowed {
            panic!("{operator:?} does not take {left:?}",);
        }
        if right != left {
            panic!(
                "both sides of {operator:?} must have the same type: left is {left:?}, right is {right:?}",
            );
        }

        if compares { bool_ty } else { left }
    }

    /// Resolves a unary expression.
    ///
    /// # Arguments
    /// - `unary`: the unary expression.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The expression, or `None` if a variable in the operand is not declared.
    ///
    /// # Panics
    /// If the operator does not take the operand's type, or the operand has an error.
    fn resolve_unary(
        &mut self,
        unary: SimpleSpanned<ast::UnaryExpr, Position>,
        scope: &Scope<'_>,
    ) -> Option<RValue> {
        let span = unary.span;
        let ast::UnaryExpr { operator, expr } = unary.inner;

        let expr_span = expr.span;
        let expr = match *expr.inner {
            Expr::Primary(Spanned { inner: PrimaryExpr::Literal(literal), .. })
                if operator.inner == UnaryOperator::Negative =>
            {
                let literal = self.resolve_literal(literal.inner, true);
                Spanned { inner: Box::new(literal), span: expr_span }
            }
            expr => {
                self.resolve_rvalue(Spanned { inner: Box::new(expr), span: expr_span }, scope)?
            }
        };
        let operand = expr.inner.ty;

        let bool_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Boolean);

        let allowed = match operator.inner {
            UnaryOperator::Negative => {
                operand.is_float() || (operand.is_integer() && !operand.is_unsigned())
            }
            // logical only: on an integer, MIR's Not would be bitwise
            UnaryOperator::Not => operand == bool_ty,
            UnaryOperator::BitwiseNot => operand.is_integer(),
        };

        if !allowed {
            panic!("{:?} does not take {operand:?}", operator.inner);
        }

        Some(RValue {
            kind: RValueKind::Unary(Spanned { inner: hir::UnaryExpr { operator, expr }, span }),
            ty: operand,
        })
    }

    /// Resolves a literal.
    ///
    /// # Arguments
    /// - `literal`: the literal.
    /// - `negated`: whether the literal is the operand of a `-`, which puts one more in range of a signed
    ///   type, such as 2^63 of an i64.
    ///
    /// # Panics
    /// If an integer is out of range of its type.
    fn resolve_literal(&self, literal: ast::LiteralExpr, negated: bool) -> RValue {
        let types = self.ctx.type_arena;
        let ty = match &literal.value.inner {
            Literal::Int(value, suffix) => {
                let (ty, max) = match suffix {
                    IntSuffix::I8 => (BasicType::I8, i8::MAX as u64 + negated as u64),
                    IntSuffix::U8 => (BasicType::U8, u8::MAX as u64),
                    IntSuffix::I32 => (BasicType::I32, i32::MAX as u64 + negated as u64),
                    IntSuffix::U32 => (BasicType::U32, u32::MAX as u64),
                    IntSuffix::I64 => (BasicType::I64, i64::MAX as u64 + negated as u64),
                    IntSuffix::U64 => (BasicType::U64, u64::MAX),
                };
                if *value > max {
                    panic!("integer literal is out of range");
                }
                types.basic(ty)
            }
            Literal::Float(_, FloatSuffix::F32) => types.basic(BasicType::F32),
            Literal::Float(_, FloatSuffix::F64) => types.basic(BasicType::F64),
            Literal::Bool(_) => types.basic(BasicType::Boolean),
            Literal::String(s) => {
                let char_ty = types.basic(BasicType::U8);
                types.ptr(types.array(char_ty, s.len() as u64 + 1))
            }
        };

        RValue { kind: RValueKind::Literal(literal.value), ty }
    }

    /// Resolves a loop.
    ///
    /// # Arguments
    /// - `loop_expr`: the loop.
    /// - `scope`: the scope it is in.
    /// - `require_lvalue`: whether it has to be an lvalue.
    ///
    /// # Returns
    /// The loop, or `None` if a variable in its condition is not declared. It yields the address of its value
    /// if `require_lvalue` is set.
    ///
    /// # Panics
    /// If the condition is not a bool, the body and the `else` have different types, a `while` that yields
    /// a value has no `else`, or a part of the loop has an error.
    fn resolve_loop(
        &mut self,
        loop_expr: SimpleSpanned<ast::LoopExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
    ) -> Option<RValue> {
        let span = loop_expr.span;
        let ast::LoopExpr { condition, body, otherwise } = loop_expr.inner;
        let types = self.ctx.type_arena;

        let condition = condition.map(|condition| {
            let condition = self.resolve_rvalue(condition, scope)?;
            let ty = condition.inner.ty;
            if ty != types.basic(BasicType::Boolean) {
                panic!("Loop condition must be of type bool, got {:?}", ty);
            }
            Some(condition)
        });

        // reaching the end of the body runs it again, so it doesn't have to end in a `result`
        let (body, ty) = match self.resolve_block(body, scope, require_lvalue, true) {
            Some((body, ty)) => (Some(body), MaybeTy::Known(ty)),
            None => (None, MaybeTy::Unknown),
        };

        if ty != MaybeTy::Known(types.basic(BasicType::Void))
            && condition.is_some()
            && otherwise.is_none()
        {
            panic!("non-void while without else has undefined result");
        }

        let otherwise = otherwise.map(|otherwise| {
            let (otherwise, else_ty) =
                match self.resolve_block(otherwise, scope, require_lvalue, false) {
                    Some((otherwise, else_ty)) => (Some(otherwise), MaybeTy::Known(else_ty)),
                    None => (None, MaybeTy::Unknown),
                };

            if ty != else_ty {
                panic!(
                    "While loop block has type {:?} while else block has type {:?}",
                    ty, else_ty
                );
            }
            otherwise
        });

        // only now, so that the blocks are resolved even if the condition isn't
        let condition = match condition {
            Some(condition) => Some(condition?),
            None => None,
        };

        Some(RValue {
            kind: RValueKind::Loop(Spanned {
                inner: hir::LoopExpr { condition, body: body?, otherwise: otherwise? },
                span,
            }),
            ty: self.yielded_type(ty.known()?, require_lvalue),
        })
    }

    /// Resolves an if expression.
    ///
    /// # Arguments
    /// - `if_expr`: the if expression.
    /// - `scope`: the scope it is in.
    /// - `require_lvalue`: whether it has to be an lvalue.
    ///
    /// # Returns
    /// The if expression, or `None` if a variable in a condition is not declared. It yields the address of its
    /// value if `require_lvalue` is set.
    ///
    /// # Panics
    /// If a condition is not a bool, the blocks have different types, an `if` that yields a value has no
    /// `else`, or a part of it has an error.
    fn resolve_if(
        &mut self,
        if_expr: SimpleSpanned<ast::IfExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
    ) -> Option<RValue> {
        let span = if_expr.span;
        let types = self.ctx.type_arena;

        let mut ty: Option<MaybeTy> = None;
        let mut check_block_ty = |block_ty: MaybeTy| {
            let ty = *ty.get_or_insert(block_ty);
            if ty != block_ty {
                panic!("Mismatched type {:?} and {:?}", ty, block_ty);
            }
        };

        let mut branches = vec![];

        for branch in if_expr.inner.branches {
            let condition = self.resolve_rvalue(branch.inner.condition, scope);
            if let Some(condition) = &condition
                && condition.inner.ty != types.basic(BasicType::Boolean)
            {
                panic!(
                    "If condition must be of type bool, got {:?}",
                    condition.inner.ty
                );
            }

            let (body, body_ty) =
                match self.resolve_block(branch.inner.body, scope, require_lvalue, false) {
                    Some((body, body_ty)) => (Some(body), MaybeTy::Known(body_ty)),
                    None => (None, MaybeTy::Unknown),
                };
            check_block_ty(body_ty);

            if let (Some(condition), Some(body)) = (condition, body) {
                branches.push(Some(Spanned {
                    inner: hir::IfBranch { condition, body },
                    span: branch.span,
                }));
            } else {
                branches.push(None);
            }
        }

        let otherwise = if_expr
            .inner
            .otherwise
            .map(|otherwise| {
                let (otherwise, else_ty) =
                    match self.resolve_block(otherwise, scope, require_lvalue, false) {
                        Some((otherwise, else_ty)) => (Some(otherwise), MaybeTy::Known(else_ty)),
                        None => (None, MaybeTy::Unknown),
                    };
                check_block_ty(else_ty);
                otherwise
            });

        let ty = ty.unwrap();
        if ty != MaybeTy::Known(types.basic(BasicType::Void)) && otherwise.is_none() {
            panic!("non-void if without else has undefined result");
        }

        let branches = branches
            .into_iter()
            .collect::<Option<Vec<_>>>()?;

        Some(RValue {
            kind: RValueKind::If(Spanned {
                inner: hir::IfExpr { branches, otherwise: otherwise? },
                span,
            }),
            ty: self.yielded_type(ty.known()?, require_lvalue),
        })
    }

    /// Resolves a block that is an expression of its own.
    ///
    /// # Arguments
    /// - `block`: the block.
    /// - `scope`: the scope it is in.
    /// - `require_lvalue`: whether it has to be an lvalue.
    ///
    /// # Returns
    /// The block. It yields the address of its value if `require_lvalue` is set.
    ///
    /// # Panics
    /// If the block has an error.
    fn resolve_block_expr(
        &mut self,
        block: SimpleSpanned<ast::BlockExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
    ) -> Option<RValue> {
        let (block, ty) = self.resolve_block(block, scope, require_lvalue, false)?;
        Some(RValue {
            kind: RValueKind::Block(block),
            ty: self.yielded_type(ty, require_lvalue),
        })
    }

    /// Resolves a block, which is a scope of its own.
    ///
    /// # Arguments
    /// - `block`: the block.
    /// - `scope`: the scope around it.
    /// - `require_lvalue`: whether it has to be an lvalue, so that its `result`s yield addresses.
    /// - `allow_undefined_result`: whether a block that yields a value can end without a `result`.
    ///
    /// # Returns
    /// The block, and the type of its value: not of the address, even if `require_lvalue` is set.
    ///
    /// # Panics
    /// If the block has to be an lvalue but yields nothing, can end without the `result` it needs, has
    /// a `result` that is not its last statement, or has an error in it.
    fn resolve_block(
        &mut self,
        block: SimpleSpanned<ast::BlockExpr, Position>,
        scope: &Scope<'_>,
        require_lvalue: bool,
        allow_undefined_result: bool,
    ) -> Option<(SimpleSpanned<hir::BlockExpr, Position>, Ty)> {
        self.block_stack
            .push((None, require_lvalue));

        let mut block_scope = Scope {
            poisoned: scope.poisoned,
            vars: HashMap::new(),
            parent: Some(scope),
        };
        let mut statements = block.inner.statements;
        let result = match statements.pop() {
            Some(Spanned { inner: ast::Statement::Result(result), .. }) => Some(result),
            Some(last) => {
                statements.push(last);
                None
            }
            None => None,
        };

        let statements = statements
            .into_iter()
            .filter_map(|statement| self.resolve_statement(statement, &mut block_scope))
            .collect();
        let result = result.map(|result| self.resolve_result(result, &block_scope));

        let void_ty = self
            .ctx
            .type_arena
            .basic(BasicType::Void);

        let (result_ty, _) = self.block_stack.pop().unwrap();
        if require_lvalue && result_ty.is_none() {
            panic!("Expression without a value cannot be an lvalue");
        }
        let ty = result_ty.unwrap_or(MaybeTy::Known(void_ty));

        if !allow_undefined_result && result.is_none() && ty != MaybeTy::Known(void_ty) {
            panic!("Block has undefined result");
        }

        let block = Spanned {
            inner: hir::BlockExpr { statements, result: result? },
            span: block.span,
        };
        Some((block, ty.known()?))
    }

    /// Gets the type that a block, `if` or loop yields in the HIR.
    ///
    /// # Arguments
    /// - `ty`: the type of its value.
    /// - `require_lvalue`: whether it has to be an lvalue, so that it yields the value's address.
    fn yielded_type(&self, ty: Ty, require_lvalue: bool) -> Ty {
        if require_lvalue {
            self.ctx.type_arena.ptr(ty)
        } else {
            ty
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_name_resolution.rs"]
mod test_name_resolution;

#[cfg(test)]
#[path = "test/test_type_checking.rs"]
mod test_type_checking;
