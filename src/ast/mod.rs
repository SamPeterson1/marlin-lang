/// Declares `$wrapper<P>`, the phase-typed handle to `$raw<P>`.
/// It derefs (mutably too) to the raw node, so fields are used directly; phase-gated getters and transitions live on
/// the wrapper. Defined before the `mod` declarations so every node module can use it.
macro_rules! node_wrapper {
    ($wrapper:ident, $raw:ident) => {
        #[doc = concat!("Phase-typed handle to [`", stringify!($raw), "`].")]
        #[repr(transparent)]
        #[derive(Clone, PartialEq)]
        pub struct $wrapper<P>($raw<P>);

        impl<P> $wrapper<P> {
            pub fn into_raw(self) -> $raw<P> {
                self.0
            }
        }

        impl<P> From<$raw<P>> for $wrapper<P> {
            fn from(raw: $raw<P>) -> Self {
                Self(raw)
            }
        }

        impl<P> std::ops::Deref for $wrapper<P> {
            type Target = $raw<P>;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl<P> std::ops::DerefMut for $wrapper<P> {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl<P> std::fmt::Debug for $wrapper<P>
        where
            $raw<P>: std::fmt::Debug,
        {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

mod assignment_expr;
mod block_expr;
mod declaration_expr;
mod if_expr;
mod literal_expr;
mod loop_expr;
mod parsed_type;
mod primary_expr;
mod result_statement;
mod var_expr;
mod expr;

#[cfg(test)]
#[path = "test/test_utils.rs"]
pub(crate) mod test_utils;

pub use assignment_expr::{AssignmentExpr, RawAssignmentExpr};
pub use block_expr::{BlockExpr, RawBlockExpr};
use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::{choice, recursive}, span::{SimpleSpan, SimpleSpanned, Spanned}};
pub use declaration_expr::{DeclarationExpr, RawDeclarationExpr};
pub use expr::{BinaryExpr, BinaryOperator, Expr, RawBinaryExpr, RawUnaryExpr, UnaryExpr, UnaryOperator};
pub use if_expr::{IfExpr, RawIfExpr};
pub use literal_expr::{Literal, LiteralExpr};
pub use loop_expr::{LoopExpr, RawLoopExpr};
pub use parsed_type::{ParsedType, ParsedTypeEnum};
pub use primary_expr::PrimaryExpr;
pub use result_statement::{RawResultStatement, ResultStatement};
pub use var_expr::{RawVarExpr, VarExpr, VarId};


use serde::Serialize;
use std::sync::Mutex;

use crate::{compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};


#[derive(Clone, Debug, PartialEq)]
pub enum ASTNode<P> {
    Assignment(SimpleSpanned<AssignmentExpr<P>, Position>),
    Declaration(SimpleSpanned<DeclarationExpr<P>, Position>),
    Result(SimpleSpanned<ResultStatement<P>, Position>),
    Expr(SimpleSpanned<Expr<P>, Position>),
}

impl ASTNode<Parsed> {
    pub fn parser<'src, I>() -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        // `node` is the recursive handle passed down to every parser that contains statements
        recursive(|node| {
            let expr = Expr::parser(node).boxed();

            choice((
                AssignmentExpr::parser(expr.clone()).spanned().map(Self::Assignment),
                DeclarationExpr::parser(expr.clone()).spanned().map(Self::Declaration),
                ResultStatement::parser(expr.clone()).spanned().map(Self::Result),
                expr.spanned().map(Self::Expr),
            ))
                .labelled("AST node")
        })
    }
}

impl<P: NextPhase> ASTNode<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> ASTNode<P::Next> {
        match self {
            Self::Assignment(node) => ASTNode::Assignment(visit_spanned(node, |node, span| visitor.visit_assignment(node, span))),
            Self::Declaration(node) => ASTNode::Declaration(visit_spanned(node, |node, span| visitor.visit_declaration(node, span))),
            Self::Result(node) => ASTNode::Result(visit_spanned(node, |node, span| visitor.visit_result(node, span))),
            Self::Expr(node) => ASTNode::Expr(visit_spanned(node, |node, span| visitor.visit_expr(node, span))),
        }
    }
}

/// Rebuilds a spanned child by passing its inner node and span to `visit`, keeping the span.
pub(crate) fn visit_spanned<T, U>(
    node: SimpleSpanned<T, Position>,
    visit: impl FnOnce(T, SimpleSpan<Position>) -> U,
) -> SimpleSpanned<U, Position> {
    let span = node.span;
    Spanned { inner: visit(node.inner, span), span }
}

#[cfg(test)]
#[path = "test/test_ast_node.rs"]
mod test;
