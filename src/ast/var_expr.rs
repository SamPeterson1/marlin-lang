use std::fmt::Display;

use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::ParsedTypeEnum, compiler::type_checker::ResolvedType, lexer::{Position, Token}};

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
    pub is_address_of: bool,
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
        just(Token::Ampersand).or_not().then(
        select! {
            Token::Identifier(name) => name
        }
            .spanned())
            .map(|(ampersand, name): (Option<Token>, SimpleSpanned<String, Position>)| Self { name, is_address_of: ampersand.is_some(), id: None, ty: None })
            .labelled("variable")
    }
}

#[cfg(test)]
#[path = "test/test_var_expr.rs"]
mod test;
