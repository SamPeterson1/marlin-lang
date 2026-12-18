use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {    
    Int (u64),
    Double (f64),
    Bool (bool),
    Char (char),
    String (String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiteralExpr {
    pub value: SimpleSpanned<Literal, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

impl LiteralExpr {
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
            Token::IntLiteral(value) => Literal::Int(value),
            Token::DoubleLiteral(value) => Literal::Double(value.into()),
            Token::BoolLiteral(value) => Literal::Bool(value),
            Token::CharLiteral(value) => Literal::Char(value),
            Token::StringLiteral(value) => Literal::String(value),
        }
        .spanned()
        .map(|value| Self { value, ty: None })
        .labelled("literal")
    }
}

#[cfg(test)]
#[path ="test/test_literal_expr.rs"]
mod test;
