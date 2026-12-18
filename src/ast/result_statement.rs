use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::expr::Expr;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Debug, PartialEq)]
pub struct ResultStatement {
    /// How many blocks beyond the nearest one to exit: 0 for `result`, 1 for `result!`, ...
    pub depth: usize,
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
        // result[!...] expr
        select! { Token::Result(depth) => depth }
            .then(expr.spanned())
            .map(|(depth, expr)| Self { depth, expr })
            .labelled("result statement")
    }
}

#[cfg(test)]
#[path = "test/test_result_statement.rs"]
mod test;
