use chumsky::{Parser, error::Rich, extra, input::IterInput, primitive::just, span::{SimpleSpan, SimpleSpanned}};
use serde::Serialize;

use crate::{ast::{ASTNode, PrimaryExpr, VarExpr, expr::Expr, visit_spanned}, compiler::visit::{ASTVisitor, NextPhase, Parsed}, lexer::{Position, Token}};

#[derive(Clone, Debug, PartialEq)]
pub struct RawAssignmentExpr<P> {
    pub assignee: SimpleSpanned<Box<ASTNode<P>>, Position>,
    pub expr: SimpleSpanned<Box<ASTNode<P>>, Position>,
}

node_wrapper!(AssignmentExpr, RawAssignmentExpr);

impl AssignmentExpr<Parsed> {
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
        // var = expr
        // (lvalues are always vars for now; this becomes a dedicated lvalue parser later)
        let assignee = VarExpr::parser()
            .spanned().map(PrimaryExpr::Var)
            .spanned().map(Expr::Primary)
            .spanned().map(ASTNode::Expr)
            .map(Box::new).spanned();

        assignee
            .then_ignore(just(Token::Assignment))
            .then(expr.spanned().map(ASTNode::Expr).map(Box::new).spanned())
            .map(|(assignee, expr)| Self::from(RawAssignmentExpr { assignee, expr }))
            .labelled("assignment")
    }
}

impl<P: NextPhase> AssignmentExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> AssignmentExpr<P::Next> {
        let RawAssignmentExpr { assignee, expr } = self.0;

        AssignmentExpr(RawAssignmentExpr {
            assignee: visit_spanned(assignee, |node, span| Box::new(visitor.visit_node(*node, span))),
            expr: visit_spanned(expr, |node, span| Box::new(visitor.visit_node(*node, span))),
        })
    }
}

#[cfg(test)]
#[path = "test/test_assignment_expr.rs"]
mod test;
