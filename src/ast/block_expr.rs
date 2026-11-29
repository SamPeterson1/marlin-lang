use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};

use crate::{ast::{ASTNode, visit_spanned}, compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct RawBlockExpr<P> {
    pub statements: Vec<SimpleSpanned<ASTNode<P>, Position>>,
}

node_wrapper!(BlockExpr, RawBlockExpr);

impl BlockExpr<Parsed> {
    pub fn parser<'src, I>(
        node: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, ASTNode<Parsed>, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
    ) -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        // { statement; statement; ... }
        node.spanned()
            .then_ignore(just(Token::Semicolon))
            .repeated()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LeftCurly), just(Token::RightCurly))
            .map(|statements| Self::from(RawBlockExpr { statements }))
            .labelled("block")
    }
}

impl<P: NextPhase> BlockExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> BlockExpr<P::Next> {
        BlockExpr(RawBlockExpr {
            statements: self.0.statements
                .into_iter()
                .map(|statement| visit_spanned(statement, |node, span| visitor.visit_node(node, span)))
                .collect(),
        })
    }
}

#[cfg(test)]
#[path = "test/test_block_expr.rs"]
mod test;
