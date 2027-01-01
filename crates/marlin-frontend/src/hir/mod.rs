// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// TODO: briefly describe this file.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

mod assignment_expr;
mod binary_expr;
mod block_expr;
mod call_expr;
mod cast_expr;
mod declaration_statement;
mod field_expr;
mod fn_item;
mod if_expr;
mod index_expr;
mod literal;
mod loop_expr;
mod lvalue;
mod result_statement;
mod rvalue;
mod statement;
mod unary_expr;
mod var_expr;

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

pub use assignment_expr::AssignmentExpr;
pub use binary_expr::BinaryExpr;
pub use block_expr::BlockExpr;
pub use call_expr::CallExpr;
pub use cast_expr::CastExpr;
pub use declaration_statement::DeclarationStatement;
pub use field_expr::FieldExpr;
pub use fn_item::FnItem;
pub use if_expr::IfBranch;
pub use if_expr::IfExpr;
pub use index_expr::IndexExpr;
pub use literal::Literal;
pub use loop_expr::LoopExpr;
pub use lvalue::LValue;
pub use lvalue::LValueKind;
pub use result_statement::ResultStatement;
pub use rvalue::RValue;
pub use rvalue::RValueKind;
pub use statement::Statement;
pub use unary_expr::UnaryExpr;
pub use var_expr::VarExpr;
pub use var_id::VarId;

use std::collections::HashMap;
use std::fmt;
use std::fmt::Debug;

use chumsky::span::SimpleSpan;
use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;

use crate::ast;
use crate::ast::BasicType;
use crate::ast::Expr;
use crate::compiler::CompilerContext;
use crate::compiler::types::ResolvedType;
use crate::compiler::types::Ty;
use crate::diagnostic::Diagnostic;
use crate::hir;
use crate::hir::var_id::VarIdProvider;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub enum ProgramItem {
    Fn(SimpleSpanned<FnItem, Position>),
}

pub struct Program {
    pub items: Vec<SimpleSpanned<ProgramItem, Position>>,
}

/// A type that may be unknown
#[derive(Clone, Copy)]
pub enum MaybeTy {
    Known(Ty),
    Unknown,
}

/// Lowers a program to HIR, and collects its name and type errors.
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
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) ctx: CompilerContext<'ctx>,
    /// Gives each declaration its id.
    pub(crate) id_provider: VarIdProvider,
    /// List of function types by function name.
    pub(crate) fn_types: HashMap<String, FnType>,
    /// Whether an item didn't parse. It may have been a function, so one that can't be found is not reported.
    pub(crate) has_unparsed_item: bool,
    /// The type each block `result` can exit yields so far, innermost last, and whether it has to be an lvalue.
    /// The type is None until a `result` exits it, unknown once two of them have different types, and never the
    /// type of the lvalue's address.
    pub(crate) block_stack: Vec<(Option<MaybeTy>, bool)>,
}

/// The type of a function.
#[derive(Debug, Clone)]
pub(crate) struct FnType {
    pub(crate) arg_types: Vec<MaybeTy>,
    pub(crate) ret_ty: MaybeTy,
}

/// The variables declared in one block, or the arguments of a function.
pub struct Scope<'prev> {
    /// Variables in a poisoned scope will resolve if they can be found,
    /// but will not produce `variable not found` errors
    pub(crate) poisoned: bool,
    /// Each variable's id and type, by name.
    pub(crate) vars: HashMap<String, (VarId, Option<MaybeTy>)>,
    /// The scope around this one. None for a function's arguments.
    pub(crate) parent: Option<&'prev Scope<'prev>>,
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
    pub(crate) fn known(self) -> Option<Ty> {
        match self {
            MaybeTy::Known(ty) => Some(ty),
            MaybeTy::Unknown => None,
        }
    }
}

impl Debug for MaybeTy {
    /// Writes the type the way `Ty` does, for error messages.
    ///
    /// # Arguments
    /// - `f`: the formatter to write to.
    ///
    /// # Returns
    /// `Err` if writing fails.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaybeTy::Known(ty) => ty.fmt(f),
            MaybeTy::Unknown => write!(f, "unknown"),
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
    pub fn iter(&self) -> impl Iterator<Item = &Scope<'prev>> {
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
    /// The program's HIR, or `Err` with all its name and type errors. The parser has already reported what
    /// didn't parse, so that is not in the `Err`: don't use the HIR of a program with parse errors.
    ///
    /// # Examples
    /// ```ignore
    /// let hir = HirResolver::resolve(program, CompilerContext::leak())?;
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
            has_unparsed_item: false,
            block_stack: vec![],
        };

        match resolver.resolve_program(program) {
            Some(program) if resolver.diagnostics.is_empty() => Ok(program),
            _ => Err(resolver.diagnostics),
        }
    }

    pub(super) fn maybe_ty(&mut self, ty: Result<Ty, Diagnostic>) -> MaybeTy {
        match ty {
            Ok(ty) => MaybeTy::Known(ty),
            Err(diag) => {
                self.diagnostics.push(diag);
                MaybeTy::Unknown
            }
        }
    }

    /// Splits a program into its structs and its functions, each in source order.
    ///
    /// # Arguments
    /// - `program`: the program. Items in it that didn't parse are dropped.
    ///
    /// # Returns
    /// The structs, then the functions.
    fn take_structs(
        program: ast::Program,
    ) -> (
        Vec<ast::StructItem>,
        Vec<SimpleSpanned<ast::ProgramItem, Position>>,
    ) {
        let mut structs = vec![];
        let mut others = vec![];
        for item in program.items {
            match item {
                Spanned { inner: ast::ProgramItem::Struct(struct_item), span: _ } => {
                    structs.push(struct_item.inner)
                }
                item => others.push(item),
            }
        }
        (structs, others)
    }

    /// Reports an error.
    ///
    /// # Arguments
    /// - `message`: what is wrong.
    /// - `span`: the part of the source that is wrong.
    pub(super) fn report(&mut self, message: impl Into<String>, span: SimpleSpan<Position>) {
        self.diagnostics
            .push(Diagnostic { message: message.into(), span });
    }

    /// Resolves a program: first the type of every function, so that calls can come before definitions,
    /// then the functions themselves.
    ///
    /// # Arguments
    /// - `program`: the program.
    ///
    /// # Returns
    /// The program, or `None` if an item has an error.
    pub(super) fn resolve_program(&mut self, program: ast::Program) -> Option<hir::Program> {
        let types = self.ctx.type_arena;
        self.fn_types.insert(
            "putchar".to_string(),
            FnType {
                arg_types: vec![MaybeTy::Known(types.basic(BasicType::U8))],
                ret_ty: MaybeTy::Known(types.basic(BasicType::Void)),
            },
        );
        self.fn_types.insert(
            "getchar".to_string(),
            FnType {
                arg_types: vec![],
                ret_ty: MaybeTy::Known(types.basic(BasicType::I32)),
            },
        );
        self.fn_types.insert(
            "open".to_string(),
            FnType {
                arg_types: vec![
                    MaybeTy::Known(types.ptr(types.slice(types.basic(BasicType::U8)))), // pathname
                    MaybeTy::Known(types.basic(BasicType::I32)),                        // flags
                    MaybeTy::Known(types.basic(BasicType::I32)),                        // mode
                ],
                ret_ty: MaybeTy::Known(types.basic(BasicType::I32)), // file descriptor
            },
        );

        self.fn_types.insert(
            "read".to_string(),
            FnType {
                arg_types: vec![
                    MaybeTy::Known(types.basic(BasicType::I32)), // fd
                    MaybeTy::Known(types.ptr(types.slice(types.basic(BasicType::U8)))), // buf
                    MaybeTy::Known(types.basic(BasicType::I64)), // count
                ],
                ret_ty: MaybeTy::Known(types.basic(BasicType::I64)), // size
            },
        );

        self.fn_types.insert(
            "write".to_string(),
            FnType {
                arg_types: vec![
                    MaybeTy::Known(types.basic(BasicType::I32)), // fd
                    MaybeTy::Known(types.ptr(types.slice(types.basic(BasicType::U8)))), // buf
                    MaybeTy::Known(types.basic(BasicType::I64)), // count
                ],
                ret_ty: MaybeTy::Known(types.basic(BasicType::I64)), // size
            },
        );

        self.fn_types.insert(
            "close".to_string(),
            FnType {
                arg_types: vec![MaybeTy::Known(types.basic(BasicType::I32))],
                ret_ty: MaybeTy::Known(types.basic(BasicType::I32)),
            },
        );

        self.fn_types.insert(
            "malloc".to_string(),
            FnType {
                arg_types: vec![MaybeTy::Known(types.basic(BasicType::I64))],
                ret_ty: MaybeTy::Known(types.ptr(types.slice(types.basic(BasicType::U8)))),
            },
        );

        self.fn_types.insert(
            "free".to_string(),
            FnType {
                arg_types: vec![MaybeTy::Known(
                    types.ptr(types.slice(types.basic(BasicType::U8))),
                )],
                ret_ty: MaybeTy::Known(types.basic(BasicType::Void)),
            },
        );

        let (struct_items, other_items) = Self::take_structs(program);
        self.diagnostics.extend(
            self.ctx
                .type_arena
                .define_structs(struct_items),
        );

        for item in &other_items {
            match &item.inner {
                ast::ProgramItem::Fn(fn_item) => {
                    let arg_types = fn_item
                        .args
                        .iter()
                        .map(|(_, parsed_ty)| self.maybe_ty(types.resolve_type(&parsed_ty.inner)))
                        .collect();
                    let ret_ty = self.maybe_ty(types.resolve_type(&fn_item.ret_ty.inner));

                    if self
                        .fn_types
                        .insert(fn_item.name.inner.clone(), FnType { arg_types, ret_ty })
                        .is_some()
                    {
                        self.report(
                            format!("Function {} is defined twice", fn_item.name.inner),
                            fn_item.name.span,
                        );
                    }
                }
                ast::ProgramItem::Struct(_) => unreachable!("taken above"),
                ast::ProgramItem::Error => self.has_unparsed_item = true,
            }
        }

        // every item is resolved before `?`, which stops at the first `None`
        let items: Vec<_> = other_items
            .into_iter()
            .map(|item| self.resolve_item(item))
            .collect();
        Some(hir::Program {
            items: items
                .into_iter()
                .collect::<Option<Vec<_>>>()?,
        })
    }

    /// Resolves a top-level item.
    ///
    /// # Arguments
    /// - `item`: the item.
    ///
    /// # Returns
    /// The item, or `None` if it didn't parse or has an error.
    pub(super) fn resolve_item(
        &mut self,
        item: SimpleSpanned<ast::ProgramItem, Position>,
    ) -> Option<SimpleSpanned<hir::ProgramItem, Position>> {
        Some(Spanned {
            inner: match item.inner {
                ast::ProgramItem::Fn(fn_item) => hir::ProgramItem::Fn(self.resolve_fn(fn_item)?),
                ast::ProgramItem::Struct(_) => unreachable!("taken above"),
                ast::ProgramItem::Error => return None,
            },
            span: item.span,
        })
    }

    pub(crate) fn spanned_ty(
        maybe_ty: SimpleSpanned<MaybeTy, Position>,
    ) -> Option<SimpleSpanned<Ty, Position>> {
        Some(Spanned { inner: maybe_ty.known()?, span: maybe_ty.span })
    }

    /// Resolves a type, keeping its span.
    ///
    /// # Arguments
    /// - `ty`: the type as written.
    pub(crate) fn resolve_type(
        &mut self,
        ty: SimpleSpanned<ast::ParsedType, Position>,
    ) -> SimpleSpanned<MaybeTy, Position> {
        Spanned {
            inner: self.maybe_ty(
                self.ctx
                    .type_arena
                    .resolve_type(&ty.inner),
            ),
            span: ty.span,
        }
    }

    /// Resolves an lvalue, and loads its value.
    ///
    /// # Arguments
    /// - `expr`: the lvalue.
    /// - `scope`: the scope it is in.
    ///
    /// # Returns
    /// The load, or `None` if the expression is not an lvalue or has an error.
    pub(crate) fn resolve_load(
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
    pub(crate) fn address_of(&self, lvalue: SimpleSpanned<Box<LValue>, Position>) -> RValue {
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
    /// # Returns
    /// The lvalue, or `None` if `pointer` is not a pointer.
    pub(crate) fn deref(&mut self, pointer: RValue, span: SimpleSpan<Position>) -> Option<LValue> {
        let ResolvedType::Ptr(ty) = *pointer.ty else {
            self.report(
                format!("cannot dereference {:?}: it is not a pointer", pointer.ty),
                span,
            );
            return None;
        };
        Some(LValue {
            kind: LValueKind::Deref(Box::new(Spanned { inner: pointer, span })),
            ty,
        })
    }

    /// Gets the type that a block, `if` or loop yields in the HIR.
    ///
    /// # Arguments
    /// - `ty`: the type of its value.
    /// - `require_lvalue`: whether it has to be an lvalue, so that it yields the value's address.
    pub(crate) fn yielded_type(&self, ty: Ty, require_lvalue: bool) -> Ty {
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
