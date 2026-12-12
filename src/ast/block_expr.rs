use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};

use crate::{ast::ASTNode, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct BlockExpr {
    pub statements: Vec<SimpleSpanned<ASTNode, Position>>,
}

impl BlockExpr {
    pub fn parser<'src, I>(
        node: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, ASTNode, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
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
        node.spanned()
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LeftCurly), just(Token::RightCurly))
            .map(|statements| Self { statements })
            .labelled("block")
    }
}

#[cfg(test)]
#[path = "test/test_block_expr.rs"]
mod test;
