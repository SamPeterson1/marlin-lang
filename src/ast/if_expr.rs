use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, prelude::just, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{BlockExpr, ParsedTypeEnum, expr::Expr, statement::Statement}, compiler::type_checker::ResolvedType, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct IfBranch {
    pub condition: SimpleSpanned<Box<Expr>, Position>,
    pub body: SimpleSpanned<BlockExpr, Position>,
}

/// `if c {} else if c {} ... else {}`: one flat chain, so every body is the same depth for `result`.
#[derive(Clone, Debug, PartialEq)]
pub struct IfExpr {
    /// The `if` branch, then each `else if`, tried in order.
    pub branches: Vec<IfBranch>,
    pub otherwise: Option<SimpleSpanned<BlockExpr, Position>>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

impl IfExpr {
    pub fn parser<'src, I>(
        statement: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Statement, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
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
        // if expr block {else if expr block} [else block]
        let block = BlockExpr::parser(statement).spanned().boxed();

        let branch = expr
            .map(Box::new).spanned()
            .then(block.clone())
            .map(|(condition, body)| IfBranch { condition, body });

        let else_ifs = just(Token::Else)
            .ignore_then(just(Token::If))
            .ignore_then(branch.clone())
            .repeated()
            .collect::<Vec<_>>();

        just(Token::If)
            .ignore_then(branch)
            .then(else_ifs)
            .then(just(Token::Else).ignore_then(block).or_not())
            .map(|((first, else_ifs), otherwise)| Self {
                branches: std::iter::once(first).chain(else_ifs).collect(),
                otherwise,
                ty: None,
            })
            .labelled("if expression")
    }
}

#[cfg(test)]
#[path = "test/test_if_expr.rs"]
mod test;
