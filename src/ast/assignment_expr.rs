use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::MathExpr;
use crate::ast::Statement;
use crate::ast::VarExpr;
use crate::ast::expr::Expr;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentExpr {
    pub assignee: SimpleSpanned<MathExpr, Position>,
    pub expr: SimpleSpanned<Box<Expr>, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

impl AssignmentExpr {
    pub fn parser<'src, I>(
        expr: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Expr, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
        statement: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Statement, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src
    ) -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        let assignee = MathExpr::parser(expr.clone()).spanned();
        assignee
            .then_ignore(just(Token::Assignment))
            .then(expr.map(Box::new).spanned())
            .map(|(assignee, expr)| Self { assignee, expr, ty: None })
            .labelled("assignment")
    }
}

#[cfg(test)]
#[path = "test/test_assignment_expr.rs"]
mod test;
