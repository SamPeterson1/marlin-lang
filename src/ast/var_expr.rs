use std::marker::PhantomData;

use chumsky::{Parser, error::Rich, extra, input::IterInput, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{compiler::visit::{HasPhase, NextPhase, Parsed, Resolved}, lexer::{Position, Token}};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VarId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub struct RawVarExpr<P> {
    pub name: SimpleSpanned<String, Position>,
    // Some(_) in every phase that has passed `Resolved`. Only settable through `VarExpr<Parsed>::transition`.
    id: Option<VarId>,
    _phase: PhantomData<P>,
}

node_wrapper!(VarExpr, RawVarExpr);

impl RawVarExpr<Parsed> {
    pub fn new(name: SimpleSpanned<String, Position>) -> Self {
        Self { name, id: None, _phase: PhantomData }
    }
}

impl VarExpr<Parsed> {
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
            .map(|name| Self::from(RawVarExpr::new(name)))
            .labelled("variable")
    }

    pub fn transition(self, id: VarId) -> VarExpr<Resolved> {
        VarExpr(RawVarExpr { name: self.0.name, id: Some(id), _phase: PhantomData })
    }
}

impl<P: HasPhase<Resolved> + NextPhase> VarExpr<P> {
    pub fn transition(self) -> VarExpr<P::Next> {
        VarExpr(RawVarExpr { name: self.0.name, id: self.0.id, _phase: PhantomData })
    }
}

impl<P: HasPhase<Resolved>> VarExpr<P> {
    pub fn id(&self) -> VarId {
        self.0.id.expect("set by the Parsed -> Resolved transition")
    }
}

#[cfg(test)]
#[path = "test/test_var_expr.rs"]
mod test;
