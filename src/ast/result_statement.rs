use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};

use crate::{ast::{expr::Expr, visit_spanned}, compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct RawResultStatement<P> {
    pub expr: SimpleSpanned<Expr<P>, Position>,
}

node_wrapper!(ResultStatement, RawResultStatement);

impl ResultStatement<Parsed> {
    pub fn parser<'src, I>(
        expr: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Expr<Parsed>, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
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
            .map(|expr| Self::from(RawResultStatement { expr }))
            .labelled("result statement")
    }
}

impl<P: NextPhase> ResultStatement<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> ResultStatement<P::Next> {
        ResultStatement(RawResultStatement {
            expr: visit_spanned(self.0.expr, |expr, span| visitor.visit_expr(expr, span)),
        })
    }
}

#[cfg(test)]
#[path = "test/test_result_statement.rs"]
mod test;
