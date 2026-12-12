use std::fmt::Display;

use chumsky::{Parser, error::Rich, extra, input::IterInput, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::ParsedType, lexer::{Position, Token}};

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
    pub parsed_type: Option<ParsedType>,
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
            .map(|name| Self { name, id: None, parsed_type: None })
            .labelled("variable")
    }
}

#[cfg(test)]
#[path = "test/test_var_expr.rs"]
mod test;
