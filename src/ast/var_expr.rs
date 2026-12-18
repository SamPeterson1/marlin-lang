use std::fmt::Display;

use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VarId(pub u32);

impl Display for VarId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "var_{}", self.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VarExpr {
    pub name: SimpleSpanned<String, Position>,
    pub id: Option<VarId>,
    pub ty: Option<ResolvedType>,
}

impl VarExpr {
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
            Token::Identifier(name) => name
        }
            .spanned()
            .map(|name: SimpleSpanned<String, Position>| Self { name, id: None, ty: None })
            .labelled("variable")
    }
}

#[cfg(test)]
#[path = "test/test_var_expr.rs"]
mod test;
