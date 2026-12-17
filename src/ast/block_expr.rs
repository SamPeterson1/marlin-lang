use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};

use crate::{ast::{ParsedTypeEnum, statement::Statement}, compiler::type_checker::ResolvedType, lexer::{Position, Token}};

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
