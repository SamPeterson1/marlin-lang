use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::{choice, just, recursive}, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, BlockExpr, PrimaryExpr, expr::Expr, visit_spanned}, compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct RawIfExpr<P> {
    pub condition: SimpleSpanned<Box<ASTNode<P>>, Position>,
    pub success: SimpleSpanned<Box<ASTNode<P>>, Position>,
    pub fail: Option<SimpleSpanned<Box<ASTNode<P>>, Position>>,
}

node_wrapper!(IfExpr, RawIfExpr);

impl IfExpr<Parsed> {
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
        // if expr block [else (if | block)]
        let block = BlockExpr::parser(node)
            .spanned().map(PrimaryExpr::Block)
            .spanned().map(Expr::Primary)
            .spanned().map(ASTNode::Expr)
            .map(Box::new).spanned()
            .boxed();

        let condition = expr.spanned().map(ASTNode::Expr).map(Box::new).spanned();

        recursive(move |if_expr| {
            let else_if = if_expr
                .spanned().map(PrimaryExpr::If)
                .spanned().map(Expr::Primary)
                .spanned().map(ASTNode::Expr)
                .map(Box::new).spanned();

            let else_branch = just(Token::Else).ignore_then(choice((else_if, block.clone())));

            just(Token::If)
                .ignore_then(condition.clone())
                .then(block.clone())
                .then(else_branch.or_not())
                .map(|((condition, success), fail)| Self::from(RawIfExpr {
                    condition,
                    success,
                    fail,
                }))
        })
        .labelled("if expression")
    }
}

impl<P: NextPhase> IfExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> IfExpr<P::Next> {
        let RawIfExpr { condition, success, fail } = self.0;

        IfExpr(RawIfExpr {
            condition: visit_spanned(condition, |node, span| Box::new(visitor.visit_node(*node, span))),
            success: visit_spanned(success, |node, span| Box::new(visitor.visit_node(*node, span))),
            fail: fail.map(|fail| visit_spanned(fail, |node, span| Box::new(visitor.visit_node(*node, span)))),
        })
    }
}

#[cfg(test)]
#[path = "test/test_if_expr.rs"]
mod test;
