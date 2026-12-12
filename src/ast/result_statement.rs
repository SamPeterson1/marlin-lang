use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};

use crate::{ast::expr::Expr, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct ResultStatement {
    pub expr: SimpleSpanned<Expr, Position>,
}

impl ResultStatement {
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
        // result expr
        just(Token::Result)
            .ignore_then(expr.spanned())
            .map(|expr| Self { expr })
            .labelled("result statement")
    }
}

#[cfg(test)]
#[path = "test/test_result_statement.rs"]
mod test;
