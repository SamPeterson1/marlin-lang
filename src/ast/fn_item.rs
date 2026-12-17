use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};
use slog_async::OverflowStrategy::Block;

use crate::{ast::{BlockExpr, ParsedType, VarId, statement::Statement}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct FnItem {
    pub name: SimpleSpanned<String, Position>,
    pub args: Vec<(SimpleSpanned<String, Position>, Option<VarId>, ParsedType)>,
    pub ret_ty: ParsedType,
    pub body: BlockExpr
}

impl FnItem {
    //fn <name> (arg1: ty, arg2: ty)
    pub fn parser<'src, I>() -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        just(Token::Fn).ignore_then(select! {
            Token::Identifier(name) => name
        }.spanned()).then_ignore(just(Token::LeftParen)).then(
            select! {
                Token::Identifier(name) => name
            }.spanned().then_ignore(just(Token::Colon)).then(ParsedType::parser()).map(|(name, ty)| (name, None, ty)).separated_by(just(Token::Comma)).collect()
        ).then_ignore(just(Token::RightParen))
        .then_ignore(just(Token::Arrow))
        .then(ParsedType::parser())
        .then(BlockExpr::parser(Statement::parser()))
        .map(
            |(((name, args), ret_ty), body)| FnItem {name, args, ret_ty, body}
        )
    }
}
