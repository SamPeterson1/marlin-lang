use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::{choice, just, recursive}, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, BlockExpr, expr::Expr}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct IfExpr {
    pub condition: SimpleSpanned<Box<Expr>, Position>,
    pub success: SimpleSpanned<Box<ASTNode>, Position>,
    pub fail: Option<SimpleSpanned<Box<ASTNode>, Position>>,
}

impl IfExpr {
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
        // if expr block [else (if | block)]
        let block = BlockExpr::parser(node)
            .spanned().map(Expr::Block)
            .spanned().map(ASTNode::Expr)
            .map(Box::new).spanned()
            .boxed();

        let condition = expr.map(Box::new).spanned();

        recursive(move |if_expr| {
            let else_if = if_expr
                .spanned().map(Expr::If)
                .spanned().map(ASTNode::Expr)
                .map(Box::new).spanned();

            let else_branch = just(Token::Else).ignore_then(choice((else_if, block.clone())));

            just(Token::If)
                .ignore_then(condition.clone())
                .then(block.clone())
                .then(else_branch.or_not())
                .map(|((condition, success), fail)| Self {
                    condition,
                    success,
                    fail,
                })
        })
        .labelled("if expression")
    }
}

#[cfg(test)]
#[path = "test/test_if_expr.rs"]
mod test;
