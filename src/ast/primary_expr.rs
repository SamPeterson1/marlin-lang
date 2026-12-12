use chumsky::{Parser, error::Rich, extra, input::IterInput, prelude::choice, primitive::just, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{Expr, LiteralExpr, VarExpr}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub enum PrimaryExpr {
    Literal(SimpleSpanned<LiteralExpr, Position>),
    Var(SimpleSpanned<VarExpr, Position>),
    Parens(SimpleSpanned<Box<Expr>, Position>),
}

impl PrimaryExpr {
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
        choice((
            LiteralExpr::parser().spanned().map(Self::Literal),
            VarExpr::parser().spanned().map(Self::Var),
            expr.map(Box::new).spanned().delimited_by(just(Token::LeftParen), just(Token::RightParen)).map(Self::Parens),
        ))
            .labelled("primary expression")
    }
}
