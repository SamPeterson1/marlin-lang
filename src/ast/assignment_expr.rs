use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{VarExpr, expr::Expr}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentExpr {
    pub assignee: SimpleSpanned<Box<VarExpr>, Position>,
    pub expr: SimpleSpanned<Box<Expr>, Position>,
}

impl AssignmentExpr {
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
        // var = expr
        // (lvalues are always vars for now; this becomes a dedicated lvalue parser later)
        let assignee = VarExpr::parser()
            .map(Box::new).spanned();

        assignee
            .then_ignore(just(Token::Assignment))
            .then(expr.map(Box::new).spanned())
            .map(|(assignee, expr)| Self { assignee, expr })
            .labelled("assignment")
    }
}

#[cfg(test)]
#[path = "test/test_assignment_expr.rs"]
mod test;
