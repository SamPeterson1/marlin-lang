use std::fmt::Debug;

use chumsky::extra::ParserExtra;
use chumsky::input::MapExtra;
use chumsky::{input::IterInput, span::SimpleSpanned};
use chumsky::prelude::*;
use chumsky::pratt::*;

use crate::ast::{ASTNode, visit_spanned};
use crate::compiler::visit::{ASTVisitor, NextPhase, Parsed};
use crate::ast::primary_expr::PrimaryExpr;
use crate::lexer::Token;
use crate::{lexer::Position};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BinaryOperator {
    Plus,
    Minus,
    Times,
    Divide,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Equal,
    NotEqual,
    And,
    Or,
    BitwiseOr,
    BitwiseAnd,
    BitwiseXor,
    Modulo,
    LeftShift,
    RightShift,
}

impl TryFrom<Token> for BinaryOperator {
    type Error = ();

    fn try_from(value: Token) -> Result<Self, Self::Error> {
        match value {
            Token::Plus => Ok(BinaryOperator::Plus),
            Token::Minus => Ok(BinaryOperator::Minus),
            Token::Star => Ok(BinaryOperator::Times),
            Token::Slash => Ok(BinaryOperator::Divide),
            Token::Greater => Ok(BinaryOperator::Greater),
            Token::GreaterEqual => Ok(BinaryOperator::GreaterEqual),
            Token::Less => Ok(BinaryOperator::Less),
            Token::LessEqual => Ok(BinaryOperator::LessEqual),
            Token::Equal => Ok(BinaryOperator::Equal),
            Token::NotEqual => Ok(BinaryOperator::NotEqual),
            Token::And => Ok(BinaryOperator::And),
            Token::Or => Ok(BinaryOperator::Or),
            Token::Bar => Ok(BinaryOperator::BitwiseOr),
            Token::Ampersand => Ok(BinaryOperator::BitwiseAnd),
            Token::Carat => Ok(BinaryOperator::BitwiseXor),
            Token::Percentage => Ok(BinaryOperator::Modulo),
            Token::LeftShift => Ok(BinaryOperator::LeftShift),
            Token::RightShift => Ok(BinaryOperator::RightShift),
            _ => Err(()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RawBinaryExpr<P> {
    pub left: SimpleSpanned<Box<Expr<P>>, Position>,
    pub operator: SimpleSpanned<BinaryOperator, Position>,
    pub right: SimpleSpanned<Box<Expr<P>>, Position>,
}

node_wrapper!(BinaryExpr, RawBinaryExpr);

impl<P: NextPhase> BinaryExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> BinaryExpr<P::Next> {
        let RawBinaryExpr { left, operator, right } = self.0;

        BinaryExpr(RawBinaryExpr {
            left: visit_spanned(left, |expr, span| Box::new(visitor.visit_expr(*expr, span))),
            operator,
            right: visit_spanned(right, |expr, span| Box::new(visitor.visit_expr(*expr, span))),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryOperator {
    Deref,
    Not,
    Negative,
    BitwiseNot,
}

impl TryFrom<Token> for UnaryOperator {
    type Error = ();

    fn try_from(value: Token) -> Result<Self, Self::Error> {
        match value {
            Token::Star => Ok(UnaryOperator::Deref),
            Token::Not => Ok(UnaryOperator::Not),
            Token::Minus => Ok(UnaryOperator::Negative),
            Token::Tilda => Ok(UnaryOperator::BitwiseNot),
            _ => Err(())
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RawUnaryExpr<P> {
    pub operator: SimpleSpanned<UnaryOperator, Position>,
    pub expr: SimpleSpanned<Box<Expr<P>>, Position>,
}

node_wrapper!(UnaryExpr, RawUnaryExpr);

impl<P: NextPhase> UnaryExpr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> UnaryExpr<P::Next> {
        let RawUnaryExpr { operator, expr } = self.0;

        UnaryExpr(RawUnaryExpr {
            operator,
            expr: visit_spanned(expr, |expr, span| Box::new(visitor.visit_expr(*expr, span))),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr<P> {
    Binary(SimpleSpanned<BinaryExpr<P>, Position>),
    Unary(SimpleSpanned<UnaryExpr<P>, Position>),
    Primary(SimpleSpanned<PrimaryExpr<P>, Position>),
}

impl<P: NextPhase> Expr<P> {
    pub fn walk<V: ASTVisitor<P> + ?Sized>(self, visitor: &mut V) -> Expr<P::Next> {
        match self {
            Self::Binary(node) => Expr::Binary(visit_spanned(node, |node, span| visitor.visit_binary(node, span))),
            Self::Unary(node) => Expr::Unary(visit_spanned(node, |node, span| visitor.visit_unary(node, span))),
            Self::Primary(node) => Expr::Primary(visit_spanned(node, |node, span| visitor.visit_primary(node, span))),
        }
    }
}

impl Expr<Parsed> {
    pub fn parser<'src, I>(
        node: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, ASTNode<Parsed>, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
    ) -> impl Parser<
        'src, 
        IterInput<I, SimpleSpan<Position>>, 
        Self, 
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where 
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        // operator parsers output `Spanned<Token>` so the operator's own span can be stored
        fn fold_binary<'src, I, E>() -> impl Fn(Spanned<Expr<Parsed>, I::Span>, Spanned<Token, I::Span>, Spanned<Expr<Parsed>, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<Expr<Parsed>, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |left, op, right, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let binary = BinaryExpr::from(RawBinaryExpr { left: Spanned { inner: Box::new(left.inner), span: left.span }, operator, right: Spanned { inner: Box::new(right.inner), span: right.span } });
                Spanned { inner: Expr::Binary(Spanned { inner: binary, span }), span }
            }
        }

        fn fold_unary_prefix<'src, I, E>() -> impl Fn(Spanned<Token, I::Span>, Spanned<Expr<Parsed>, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<Expr<Parsed>, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |op, expr, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let unary = UnaryExpr::from(RawUnaryExpr { operator, expr: Spanned { inner: Box::new(expr.inner), span: expr.span } });
                Spanned { inner: Expr::Unary(Spanned { inner: unary, span }), span }
            }
        }

        fn fold_unary_postfix<'src, I, E>() -> impl Fn(Spanned<Expr<Parsed>, I::Span>, Spanned<Token, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<Expr<Parsed>, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |expr, op, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let unary = UnaryExpr::from(RawUnaryExpr { operator, expr: Spanned { inner: Box::new(expr.inner), span: expr.span } });
                Spanned { inner: Expr::Unary(Spanned { inner: unary, span }), span }
            }
        }

        recursive(|expr| {
            PrimaryExpr::parser(node, expr).spanned().map(Expr::Primary).spanned().pratt((
                infix(
                    Associativity::Left(0),
                    just(Token::Or).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(1),
                    just(Token::And).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(2),
                    just(Token::Bar).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(3),
                    just(Token::Carat).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(4),
                    just(Token::Ampersand).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(5),
                    one_of([Token::Equal, Token::NotEqual]).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(6),
                    one_of([Token::Less, Token::LessEqual, Token::Greater, Token::GreaterEqual]).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(7),
                    one_of([Token::LeftShift, Token::RightShift]).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(8),
                    one_of([Token::Plus, Token::Minus]).spanned(),
                    fold_binary()
                ),
                infix(
                    Associativity::Left(9),
                    one_of([Token::Star, Token::Slash, Token::Percentage]).spanned(),
                    fold_binary()
                ),
                prefix(
                    10,
                    one_of(&[Token::Star, Token::Not, Token::Minus, Token::Tilda]).spanned(),
                    fold_unary_prefix()
                ),
            ))
            .map(|expr: SimpleSpanned<Expr<Parsed>, Position>| expr.inner)
        })
    }
}

#[cfg(test)]
#[path = "test/test_expr.rs"]
mod test;
