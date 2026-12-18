use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::statement::Statement;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Debug, PartialEq)]
pub struct BlockExpr {
    pub statements: Vec<SimpleSpanned<Statement, Position>>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

impl BlockExpr {
    pub fn parser<'src, I>(
        statement: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Statement, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
    ) -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        // { statement statement ... } (each statement brings its own `;`)
        statement.spanned()
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LeftCurly), just(Token::RightCurly))
            .map(|statements| Self { statements, ty: None })
            .labelled("block")
    }
}

#[cfg(test)]
#[path = "test/test_block_expr.rs"]
mod test;
