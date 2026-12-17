use chumsky::{Parser, error::Rich, extra, input::{Input, IterInput}, select, span::{SimpleSpan, SimpleSpanned}};
use chumsky::prelude::*;
use serde::Serialize;

use crate::{ast::{ParsedType, ParsedTypeEnum}, compiler::type_checker::ResolvedType, lexer::{Position, PositionRange, Token::{self, Alloc}}};

#[derive(Debug, Clone, PartialEq)]
pub struct AllocExpr {
    pub alloc_ty: ParsedType,
    pub size: u64,
    pub ty: Option<ResolvedType>,
}

impl AllocExpr {
    pub fn parser<'src, I>() -> impl Parser<
        'src, 
        IterInput<I, SimpleSpan<Position>>, 
        Self, 
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where 
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        just(Token::Alloc)
        .ignore_then(
            ParsedType::parser().then(
                select! {
                    Token::IntLiteral(value) => value
                }.delimited_by(just(Token::LeftSquare), just(Token::RightSquare))
            )
        ).map(|(alloc_ty, size)| AllocExpr { alloc_ty, size, ty: None })
    }
}
