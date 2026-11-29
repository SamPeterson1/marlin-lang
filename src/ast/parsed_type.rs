use chumsky::{Parser, error::Rich, extra, input::IterInput, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::lexer::{Position, Token};

#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub enum ParsedTypeEnum {
    Integer, Double, Boolean, Char, Void,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParsedType {
    pub parsed_type: SimpleSpanned<ParsedTypeEnum, Position>,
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
        .map(|parsed_type| Self { parsed_type })
        .labelled("type")
    }
}

#[cfg(test)]
#[path = "test/test_parsed_type.rs"]
mod test;
