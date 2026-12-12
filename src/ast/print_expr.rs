
use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::Expr, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct PrintExpr {
    pub expr: SimpleSpanned<Expr, Position>
}

impl PrintExpr {
    pub fn parser<'src, I>(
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
        just(Token::Print)
            .ignore_then(expr.spanned())
            .map(|expr| Self { expr })
            .labelled("print")
    }
}
