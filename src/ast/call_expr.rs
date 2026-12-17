use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};

use crate::{ast::{Expr, ParsedTypeEnum}, compiler::type_checker::ResolvedType, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct CallExpr {
    pub fn_name: SimpleSpanned<String, Position>,
    pub args: Vec<Box<Expr>>,
    pub ty: Option<ResolvedType>,
}

impl CallExpr {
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
        select! {
            Token::Identifier(fn_name) => fn_name
        }.spanned().then(
            expr.map(Box::new).separated_by(just(Token::Comma)).collect().delimited_by(just(Token::LeftParen), just(Token::RightParen))
        ).map(|(fn_name, args)| CallExpr { fn_name, args, ty: None })
    }
}
