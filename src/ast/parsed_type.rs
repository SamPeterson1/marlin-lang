use chumsky::{IterParser, Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::lexer::{Position, Token};

#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ParsedTypeEnum {
    Integer, Double, Boolean, Char, Void,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct ParsedType {
    pub parsed_type: SimpleSpanned<ParsedTypeEnum, Position>,
    pub pointer_levels: u32,
}

impl ParsedType {
    pub fn parser<'src, I>() -> impl Parser<
        'src, 
        IterInput<I, SimpleSpan<Position>>, 
        Self, 
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where 
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        select! {
            Token::Int => ParsedTypeEnum::Integer,
            Token::Double => ParsedTypeEnum::Double,
            Token::Bool => ParsedTypeEnum::Boolean,
            Token::Char => ParsedTypeEnum::Char,
            Token::Void => ParsedTypeEnum::Void,
        }
        .spanned()
        .then(just(Token::Star).repeated().count())
        .map(|(parsed_type, star_count)| Self { parsed_type, pointer_levels: star_count as u32 })
        .labelled("type")
    }
}

#[cfg(test)]
#[path = "test/test_parsed_type.rs"]
mod test;
