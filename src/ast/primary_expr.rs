use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::choice, primitive::just, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, BlockExpr, IfExpr, Literal, LiteralExpr, LoopExpr, VarExpr, expr::Expr, visit_spanned}, compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub enum PrimaryExpr<P> {
    Literal(SimpleSpanned<LiteralExpr, Position>),
    Var(SimpleSpanned<VarExpr<P>, Position>),
    Parens(SimpleSpanned<Box<Expr<P>>, Position>),
    Loop(SimpleSpanned<LoopExpr<P>, Position>),
    If(SimpleSpanned<IfExpr<P>, Position>),
    Block(SimpleSpanned<BlockExpr<P>, Position>),
}

impl PrimaryExpr<Parsed> {
    pub fn parser<'src, I>(
        node: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, ASTNode<Parsed>, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
        expr: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Expr<Parsed>, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
    ) -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        choice((
            LiteralExpr::parser().spanned().map(Self::Literal),
            VarExpr::parser().spanned().map(Self::Var),
            LoopExpr::parser(node.clone(), expr.clone()).spanned().map(Self::Loop),
            IfExpr::parser(node.clone(), expr.clone()).spanned().map(Self::If),
            BlockExpr::parser(node).spanned().map(Self::Block),
            expr.map(Box::new).spanned().delimited_by(just(Token::LeftParen), just(Token::RightParen)).map(Self::Parens),
        ))
            .labelled("primary expression")
    }
}

impl<P: NextPhase> PrimaryExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> PrimaryExpr<P::Next> {
        match self {
            Self::Literal(node) => PrimaryExpr::Literal(visit_spanned(node, |node, span| visitor.visit_literal(node, span))),
            Self::Var(node) => PrimaryExpr::Var(visit_spanned(node, |node, span| visitor.visit_var(node, span))),
            Self::Parens(node) => PrimaryExpr::Parens(visit_spanned(node, |node, span| Box::new(visitor.visit_expr(*node, span)))),
            Self::Loop(node) => PrimaryExpr::Loop(visit_spanned(node, |node, span| visitor.visit_loop(node, span))),
            Self::If(node) => PrimaryExpr::If(visit_spanned(node, |node, span| visitor.visit_if(node, span))),
            Self::Block(node) => PrimaryExpr::Block(visit_spanned(node, |node, span| visitor.visit_block(node, span))),
        }
    }
}
