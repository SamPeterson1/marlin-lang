use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::DeclarationExpr;
use crate::ast::Expr;
use crate::ast::PrintExpr;
use crate::ast::ResultStatement;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Debug, PartialEq)]
pub enum Statement {
    Declaration(SimpleSpanned<DeclarationExpr, Position>),
    Result(SimpleSpanned<ResultStatement, Position>),
    Expr(SimpleSpanned<Expr, Position>),
    Print(SimpleSpanned<PrintExpr, Position>),
}

impl Statement {
    pub fn parser<'src, I>() -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        // `node` is the recursive handle passed down to every parser that contains statements
        recursive(|node| {
            let expr = Expr::parser(node).boxed();

            // every statement ends in `;`
            choice((
                DeclarationExpr::parser(expr.clone()).spanned().map(Self::Declaration),
                ResultStatement::parser(expr.clone()).spanned().map(Self::Result),
                PrintExpr::parser(expr.clone()).spanned().map(Self::Print),
                expr.spanned().map(Self::Expr),
            ))
                .then_ignore(just(Token::Semicolon))
                .labelled("AST node")
        })
    }
}

