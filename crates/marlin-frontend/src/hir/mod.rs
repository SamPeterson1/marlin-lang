// =============================================================================
// Copyright (C) 2026 Sam Peterson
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

mod hir_resolver;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

pub use hir_resolver::HirResolver;
pub use hir_resolver::VarId;

use chumsky::span::SimpleSpanned;

use crate::ast::Literal;
use crate::compiler::types::Ty;
use crate::lexer::Position;
use crate::tree;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

pub struct VarExpr {
    pub name: SimpleSpanned<String, Position>,
    pub id: VarId,
}

/// HIR node for an index expression.
pub type IndexExpr = tree::IndexExpr<LValue, RValue>;

/// HIR node for an assignment expression.
pub type AssignmentExpr = tree::AssignmentExpr<LValue, RValue>;

pub struct LValue {
    pub kind: LValueKind,
    pub ty: Ty,
}

pub enum LValueKind {
    Var(SimpleSpanned<VarExpr, Position>),
    Deref(Box<SimpleSpanned<RValue, Position>>),
    Index(SimpleSpanned<IndexExpr, Position>),
    Assign(SimpleSpanned<AssignmentExpr, Position>),
}

pub struct RValue {
    pub kind: RValueKind,
    pub ty: Ty,
}

/// HIR node for a binary expression.
pub type BinaryExpr = tree::BinaryExpr<RValue>;

/// HIR node for a unary expression.
pub type UnaryExpr = tree::UnaryExpr<RValue>;

/// HIR node for a block expression.
pub struct BlockExpr {
    /// The statements in the block, in order, without its `result`.
    pub statements: Vec<SimpleSpanned<Statement, Position>>,
    /// The `result` at the end of the block, if any. Nothing can come after it.
    pub result: Option<SimpleSpanned<ResultStatement, Position>>,
}

pub type CastExpr = tree::CastExpr<RValue, Ty>;
pub type CallExpr = tree::CallExpr<RValue>;
pub type IfBranch = tree::IfBranch<RValue, BlockExpr>;
pub type IfExpr = tree::IfExpr<RValue, BlockExpr>;
pub type LoopExpr = tree::LoopExpr<RValue, BlockExpr>;

pub struct DeclarationStatement {
    pub identifier: SimpleSpanned<String, Position>,
    pub declaration_type: SimpleSpanned<Ty, Position>,
    pub expr: Option<SimpleSpanned<RValue, Position>>,
    pub id: VarId,
}

pub type ResultStatement = tree::ResultStatement<RValue>;

pub enum Statement {
    Declaration(SimpleSpanned<DeclarationStatement, Position>),
    Expr(SimpleSpanned<Box<RValue>, Position>),
}

pub enum RValueKind {
    Load(SimpleSpanned<Box<LValue>, Position>),
    AddressOf(SimpleSpanned<Box<LValue>, Position>),
    Literal(SimpleSpanned<Literal, Position>),
    Binary(SimpleSpanned<BinaryExpr, Position>),
    Unary(SimpleSpanned<UnaryExpr, Position>),
    Cast(SimpleSpanned<CastExpr, Position>),
    Call(SimpleSpanned<CallExpr, Position>),
    Block(SimpleSpanned<BlockExpr, Position>),
    If(SimpleSpanned<IfExpr, Position>),
    Loop(SimpleSpanned<LoopExpr, Position>),
}

pub struct FnItem {
    pub name: SimpleSpanned<String, Position>,
    pub args: Vec<(
        SimpleSpanned<String, Position>,
        SimpleSpanned<Ty, Position>,
        VarId,
    )>,
    pub ret_ty: SimpleSpanned<Ty, Position>,
    pub body: SimpleSpanned<BlockExpr, Position>,
}

pub enum ProgramItem {
    Fn(SimpleSpanned<FnItem, Position>),
}

pub struct Program {
    pub items: Vec<SimpleSpanned<ProgramItem, Position>>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
