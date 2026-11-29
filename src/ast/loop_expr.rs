use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::{choice, just}, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, AssignmentExpr, BlockExpr, DeclarationExpr, expr::Expr, visit_spanned}, compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct RawLoopExpr<P> {
    pub initial: Option<SimpleSpanned<DeclarationExpr<P>, Position>>,
    pub condition: Option<SimpleSpanned<Box<ASTNode<P>>, Position>>,
    pub increment: Option<SimpleSpanned<Box<ASTNode<P>>, Position>>,
    pub body: SimpleSpanned<BlockExpr<P>, Position>,
    pub label: Option<SimpleSpanned<String, Position>>,
}

node_wrapper!(LoopExpr, RawLoopExpr);

impl LoopExpr<Parsed> {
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
        //for [: label] ([initialization]; [condition]; [increment]) { body }
        //while [: label] condition { body }
        //loop [: label] { body }
        let body = BlockExpr::parser(node).spanned().boxed();

        let label = just(Token::Colon)
            .ignore_then(select! { Token::Identifier(name) => name }.labelled("label").spanned())
            .or_not();

        let condition = expr.clone().spanned().map(ASTNode::Expr).map(Box::new).spanned();

        let increment = choice((
            AssignmentExpr::parser(expr.clone()).spanned().map(ASTNode::Assignment),
            expr.clone().spanned().map(ASTNode::Expr),
        ))
            .map(Box::new)
            .spanned();

        let for_header = DeclarationExpr::parser(expr).spanned().or_not()
            .then_ignore(just(Token::Semicolon))
            .then(condition.clone().or_not())
            .then_ignore(just(Token::Semicolon))
            .then(increment.or_not())
            .delimited_by(just(Token::LeftParen), just(Token::RightParen));

        let for_loop = just(Token::For)
            .ignore_then(label.clone())
            .then(for_header)
            .then(body.clone())
            .map(|((label, ((initial, condition), increment)), body)| Self::from(RawLoopExpr {
                initial,
                condition,
                increment,
                body,
                label,
            }));

        let while_loop = just(Token::While)
            .ignore_then(label.clone())
            .then(condition)
            .then(body.clone())
            .map(|((label, condition), body)| Self::from(RawLoopExpr {
                initial: None,
                condition: Some(condition),
                increment: None,
                body,
                label,
            }));

        let infinite_loop = just(Token::Loop)
            .ignore_then(label)
            .then(body)
            .map(|(label, body)| Self::from(RawLoopExpr {
                initial: None,
                condition: None,
                increment: None,
                body,
                label,
            }));

        choice((for_loop, while_loop, infinite_loop)).labelled("loop")
    }
}

impl<P: NextPhase> LoopExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> LoopExpr<P::Next> {
        let RawLoopExpr { initial, condition, increment, body, label } = self.0;

        LoopExpr(RawLoopExpr {
            initial: initial.map(|initial| visit_spanned(initial, |node, span| visitor.visit_declaration(node, span))),
            condition: condition.map(|condition| visit_spanned(condition, |node, span| Box::new(visitor.visit_node(*node, span)))),
            increment: increment.map(|increment| visit_spanned(increment, |node, span| Box::new(visitor.visit_node(*node, span)))),
            body: visit_spanned(body, |node, span| visitor.visit_block(node, span)),
            label,
        })
    }
}

#[cfg(test)]
#[path = "test/test_loop_expr.rs"]
mod test;
