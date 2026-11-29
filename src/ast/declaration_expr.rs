use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, select, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, ParsedType, VarId, expr::Expr, visit_spanned}, compiler::visit::{ASTVisitor, HasPhase, NextPhase, Parsed, Resolved}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct RawDeclarationExpr<P> {
    pub identifier: SimpleSpanned<String, Position>,
    pub declaration_type: SimpleSpanned<ParsedType, Position>,
    pub expr: Option<SimpleSpanned<Box<ASTNode<P>>, Position>>,
    // Some(_) in every phase that has passed `Resolved`; outside `ast`, only settable through `DeclarationExpr<Parsed>::walk`.
    pub(super) id: Option<VarId>,
}

node_wrapper!(DeclarationExpr, RawDeclarationExpr);

impl DeclarationExpr<Parsed> {
    pub fn parser<'src, I>(
        expr: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Expr<Parsed>, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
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
            .map(|((declaration_type, identifier), expr)| Self::from(RawDeclarationExpr {
                identifier,
                declaration_type,
                expr,
                id: None,
            }))
            .labelled("declaration")
    }

    /// Visits the initializer and gives the declared variable its id.
    pub fn walk<V: ASTVisitor<Parsed> + ?Sized>(self, id: VarId, visitor: &mut V) -> DeclarationExpr<Resolved> {
        let RawDeclarationExpr { identifier, declaration_type, expr, id: _ } = self.0;

        DeclarationExpr(RawDeclarationExpr {
            identifier,
            declaration_type,
            expr: expr.map(|expr| visit_spanned(expr, |node, span| Box::new(visitor.visit_node(*node, span)))),
            id: Some(id),
        })
    }
}

impl<P: HasPhase<Resolved> + NextPhase> DeclarationExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> DeclarationExpr<P::Next> {
        let RawDeclarationExpr { identifier, declaration_type, expr, id } = self.0;

        DeclarationExpr(RawDeclarationExpr {
            identifier,
            declaration_type,
            expr: expr.map(|expr| visit_spanned(expr, |node, span| Box::new(visitor.visit_node(*node, span)))),
            id,
        })
    }
}

impl<P: HasPhase<Resolved>> DeclarationExpr<P> {
    pub fn id(&self) -> VarId {
        self.0.id.expect("set by the Parsed -> Resolved walk")
    }
}

#[cfg(test)]
#[path = "test/test_declaration_expr.rs"]
mod test;
