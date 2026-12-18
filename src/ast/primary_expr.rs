use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::AllocExpr;
use crate::ast::Expr;
use crate::ast::LiteralExpr;
use crate::ast::VarExpr;
use crate::ast::call_expr::CallExpr;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Debug, PartialEq)]
pub enum PrimaryExpr {
    Alloc(SimpleSpanned<AllocExpr, Position>),
    Literal(SimpleSpanned<LiteralExpr, Position>),
    Call(SimpleSpanned<CallExpr, Position>),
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
            AllocExpr::parser().spanned().map(Self::Alloc),
            LiteralExpr::parser().spanned().map(Self::Literal),
            CallExpr::parser(expr.clone()).spanned().map(Self::Call),
            VarExpr::parser().spanned().map(Self::Var),
            expr.map(Box::new).spanned().delimited_by(just(Token::LeftParen), just(Token::RightParen)).map(Self::Parens),
        ))
            .labelled("primary expression")
    }
}
