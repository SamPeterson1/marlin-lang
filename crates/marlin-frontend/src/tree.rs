// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Nodes shared by the AST and the HIR, generic over their children. Each tree names its own
// versions with type aliases.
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

use chumsky::span::SimpleSpanned;

use crate::ast::BinaryOperator;
use crate::ast::UnaryOperator;
use crate::lexer::Position;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// A binary expression, with operands of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct BinaryExpr<R> {
    /// The left operand.
    pub left: SimpleSpanned<Box<R>, Position>,
    /// The operator.
    pub operator: SimpleSpanned<BinaryOperator, Position>,
    /// The right operand.
    pub right: SimpleSpanned<Box<R>, Position>,
}

/// A unary expression, with an operand of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct UnaryExpr<R> {
    /// The prefix operator.
    pub operator: SimpleSpanned<UnaryOperator, Position>,
    /// The operand.
    pub expr: SimpleSpanned<Box<R>, Position>,
}

/// An index expression, with a base of type `L` and an index of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct IndexExpr<L, R> {
    /// The expression being indexed.
    pub base: SimpleSpanned<Box<L>, Position>,
    /// The expression in the brackets.
    pub index: SimpleSpanned<Box<R>, Position>,
}

/// A cast expression, from a value of type `R` to a type represented by `T`.
#[derive(Clone, Debug, PartialEq)]
pub struct CastExpr<R, T> {
    /// The value to cast.
    pub expr: SimpleSpanned<Box<R>, Position>,
    /// The type to cast it to.
    pub cast_ty: SimpleSpanned<T, Position>,
}

/// An assignment expression, with an assignee of type `L` and a value of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentExpr<L, R> {
    /// The place assigned to.
    pub assignee: SimpleSpanned<Box<L>, Position>,
    /// The value assigned.
    pub expr: SimpleSpanned<Box<R>, Position>,
}

/// A call expression, with arguments of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct CallExpr<R> {
    /// The name of the called function.
    pub fn_name: SimpleSpanned<String, Position>,
    /// The argument expressions, in order.
    pub args: Vec<SimpleSpanned<Box<R>, Position>>,
}

/// A result statement, with a value of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResultStatement<R> {
    /// How many blocks beyond the nearest one to exit: 0 for `result`, 1 for `result!`, ...
    pub depth: usize,
    /// The value the exited block yields.
    pub expr: SimpleSpanned<Box<R>, Position>,
}

/// A block expression, with statements of type `S` and a `result` value of type `R`.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockExpr<R, S> {
    /// The statements in the block, in order, without its `result`.
    pub statements: Vec<SimpleSpanned<S, Position>>,
    /// The `result` at the end of the block, if any.
    pub result: Option<SimpleSpanned<ResultStatement<R>, Position>>,
}

/// One branch of an if expression, an `if` or an `else if`, with a condition of type `R` and
/// statements of type `S`.
#[derive(Clone, Debug, PartialEq)]
pub struct IfBranch<R, S> {
    /// The condition.
    pub condition: SimpleSpanned<Box<R>, Position>,
    /// The block run when the condition is true.
    pub body: SimpleSpanned<BlockExpr<R, S>, Position>,
}

/// An if expression, with conditions of type `R` and statements of type `S`.
#[derive(Clone, Debug, PartialEq)]
pub struct IfExpr<R, S> {
    /// The `if` branch, then each `else if`, tried in order.
    pub branches: Vec<SimpleSpanned<IfBranch<R, S>, Position>>,
    /// The `else` block, if any.
    pub otherwise: Option<SimpleSpanned<BlockExpr<R, S>, Position>>,
}

/// A loop expression, with a condition of type `R` and statements of type `S`.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopExpr<R, S> {
    /// Checked before each iteration; the loop ends once it is false.
    pub condition: Option<SimpleSpanned<Box<R>, Position>>,
    /// The loop body. It is the loop's block itself, not a block of its own, so a `result` in it exits
    /// the loop.
    pub body: SimpleSpanned<BlockExpr<R, S>, Position>,
    /// The `else` block of a `while`, if any: run when the loop ends because its condition is false, not
    /// because of a `result`. Always `None` for a `loop`.
    pub otherwise: Option<SimpleSpanned<BlockExpr<R, S>, Position>>,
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
