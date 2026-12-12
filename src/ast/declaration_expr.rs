use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, ParsedType, VarId, expr::Expr}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct DeclarationExpr {
    pub identifier: SimpleSpanned<String, Position>,
    pub declaration_type: SimpleSpanned<ParsedType, Position>,
    pub expr: Option<SimpleSpanned<Box<ASTNode>, Position>>,
    pub id: Option<VarId>,
}

impl DeclarationExpr {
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
        // let type identifier [= expr]
        let identifier = select! { Token::Identifier(name) => name }
            .labelled("identifier")
            .spanned();

        let value = expr.spanned().map(ASTNode::Expr).map(Box::new).spanned();

        just(Token::Let)
            .ignore_then(ParsedType::parser().spanned())
            .then(identifier)
            .then(just(Token::Assignment).ignore_then(value).or_not())
            .map(|((declaration_type, identifier), expr)| Self {
                identifier,
                declaration_type,
                expr,
                id: None,
            })
            .labelled("declaration")
    }
}

#[cfg(test)]
#[path = "test/test_declaration_expr.rs"]
mod test;
