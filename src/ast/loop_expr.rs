use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::{choice, just}, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, BlockExpr, expr::Expr}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct LoopExpr {
    pub initial: Option<SimpleSpanned<Box<ASTNode>, Position>>,
    pub condition: Option<SimpleSpanned<Box<Expr>, Position>>,
    pub increment: Option<SimpleSpanned<Box<ASTNode>, Position>>,
    pub body: SimpleSpanned<BlockExpr, Position>,
    pub label: Option<SimpleSpanned<String, Position>>,
}

impl LoopExpr {
    pub fn parser<'src, I>(
        node: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, ASTNode, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
        expr: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Expr, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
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
        let body = BlockExpr::parser(node.clone()).spanned().boxed();

        let label = just(Token::Colon)
            .ignore_then(select! { Token::Identifier(name) => name }.labelled("label").spanned())
            .or_not();

        let condition = expr.clone().map(Box::new).spanned();

        let increment = expr.clone().spanned().map(ASTNode::Expr).map(Box::new).spanned();

        // a node brings its own `;`, so without one the `;` stands alone
        let initial = choice((
            node.map(Box::new).spanned().map(Some),
            just(Token::Semicolon).to(None),
        ));

        let for_header = initial
            .then(condition.clone().or_not())
            .then_ignore(just(Token::Semicolon))
            .then(increment.or_not())
            .delimited_by(just(Token::LeftParen), just(Token::RightParen));

        let for_loop = just(Token::For)
            .ignore_then(label.clone())
            .then(for_header)
            .then(body.clone())
            .map(|((label, ((initial, condition), increment)), body)| Self {
                initial,
                condition,
                increment,
                body,
                label,
            });

        let while_loop = just(Token::While)
            .ignore_then(label.clone())
            .then(condition)
            .then(body.clone())
            .map(|((label, condition), body)| Self {
                initial: None,
                condition: Some(condition),
                increment: None,
                body,
                label,
            });

        let infinite_loop = just(Token::Loop)
            .ignore_then(label)
            .then(body)
            .map(|(label, body)| Self {
                initial: None,
                condition: None,
                increment: None,
                body,
                label,
            });

        choice((for_loop, while_loop, infinite_loop)).labelled("loop")
    }
}

#[cfg(test)]
#[path = "test/test_loop_expr.rs"]
mod test;
