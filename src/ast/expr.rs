use std::fmt::Debug;

use chumsky::extra::ParserExtra;
use chumsky::input::IterInput;
use chumsky::input::MapExtra;
use chumsky::pratt::*;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::AssignmentExpr;
use crate::ast::BlockExpr;
use crate::ast::IfExpr;
use crate::ast::LoopExpr;
use crate::ast::primary_expr::PrimaryExpr;
use crate::ast::statement::Statement;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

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
pub struct BinaryExpr {
    pub left: SimpleSpanned<Box<MathExpr>, Position>,
    pub operator: SimpleSpanned<BinaryOperator, Position>,
    pub right: SimpleSpanned<Box<MathExpr>, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum UnaryOperator {
    Deref,
    AddressOf,
    Not,
    Negative,
    BitwiseNot,
}

impl TryFrom<Token> for UnaryOperator {
    type Error = ();

    fn try_from(value: Token) -> Result<Self, Self::Error> {
        match value {
            Token::Star => Ok(UnaryOperator::Deref),
            Token::Ampersand => Ok(UnaryOperator::AddressOf),
            Token::Not => Ok(UnaryOperator::Not),
            Token::Minus => Ok(UnaryOperator::Negative),
            Token::Tilda => Ok(UnaryOperator::BitwiseNot),
            _ => Err(())
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UnaryExpr {
    pub operator: SimpleSpanned<UnaryOperator, Position>,
    pub expr: SimpleSpanned<Box<MathExpr>, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MathExpr {
    Binary(SimpleSpanned<BinaryExpr, Position>),
    Unary(SimpleSpanned<UnaryExpr, Position>),
    Primary(SimpleSpanned<PrimaryExpr, Position>),
}

impl MathExpr {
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
        // operator parsers output `Spanned<Token>` so the operator's own span can be stored
        fn fold_binary<'src, I, E>() -> impl Fn(Spanned<MathExpr, I::Span>, Spanned<Token, I::Span>, Spanned<MathExpr, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<MathExpr, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |left, op, right, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let binary = BinaryExpr { left: Spanned { inner: Box::new(left.inner), span: left.span }, operator, right: Spanned { inner: Box::new(right.inner), span: right.span }, ty: None };
                Spanned { inner: MathExpr::Binary(Spanned { inner: binary, span }), span }
            }
        }

        fn fold_unary_prefix<'src, I, E>() -> impl Fn(Spanned<Token, I::Span>, Spanned<MathExpr, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<MathExpr, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |op, expr, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let unary = UnaryExpr { operator, expr: Spanned { inner: Box::new(expr.inner), span: expr.span }, ty: None };
                Spanned { inner: MathExpr::Unary(Spanned { inner: unary, span }), span }
            }
        }

        fn fold_unary_postfix<'src, I, E>() -> impl Fn(Spanned<MathExpr, I::Span>, Spanned<Token, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<MathExpr, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |expr, op, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let unary = UnaryExpr { operator, expr: Spanned { inner: Box::new(expr.inner), span: expr.span }, ty: None };
                Spanned { inner: MathExpr::Unary(Spanned { inner: unary, span }), span }
            }
        }

        // a[i] is sugar for *(a + i)
        fn fold_index<'src, I, E>() -> impl Fn(Spanned<MathExpr, I::Span>, Spanned<SimpleSpanned<Box<Expr>, Position>, I::Span>, &mut MapExtra<'src, '_, I, E>) -> Spanned<MathExpr, I::Span> + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |base, index, extra| {
                let span = extra.span();
                let brackets = index.span;
                let index = index.inner;
                let right = MathExpr::Primary(Spanned { span: index.span, inner: PrimaryExpr::Parens(index) });
                let sum = BinaryExpr {
                    left: Spanned { inner: Box::new(base.inner), span: base.span },
                    operator: Spanned { inner: BinaryOperator::Plus, span: brackets },
                    right: Spanned { inner: Box::new(right), span: brackets },
                    ty: None,
                };
                let deref = UnaryExpr {
                    operator: Spanned { inner: UnaryOperator::Deref, span: brackets },
                    expr: Spanned { inner: Box::new(MathExpr::Binary(Spanned { inner: sum, span })), span },
                    ty: None,
                };
                Spanned { inner: MathExpr::Unary(Spanned { inner: deref, span }), span }
            }
        }

        PrimaryExpr::parser(expr.clone()).spanned().map(MathExpr::Primary).spanned().pratt((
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
                one_of(&[Token::Star, Token::Ampersand, Token::Not, Token::Minus, Token::Tilda]).spanned(),
                fold_unary_prefix()
            ),
            // binds tighter than the prefixes, so *p[1] is *(p[1]) and &p[1] is &(p[1])
            postfix(
                11,
                expr.map(Box::new).spanned().delimited_by(just(Token::LeftSquare), just(Token::RightSquare)).spanned(),
                fold_index()
            ),
        ))
        .map(|expr: SimpleSpanned<MathExpr, Position>| expr.inner)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Assignment(SimpleSpanned<AssignmentExpr, Position>),
    Loop(SimpleSpanned<LoopExpr, Position>),
    If(SimpleSpanned<IfExpr, Position>),
    Block(SimpleSpanned<BlockExpr, Position>),
    Math(SimpleSpanned<MathExpr, Position>),
}

impl Expr {
    pub fn parser<'src, I>(
        statement: impl Parser<'src, IterInput<I, SimpleSpan<Position>>, Statement, extra::Err<Rich<'src, Token, SimpleSpan<Position>>>> + Clone + 'src,
    ) -> impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        Self,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>
    > + Clone
    where
        I: Iterator<Item = (Token, SimpleSpan<Position>)> + Clone + 'src
    {
        recursive(|expr| {
            choice((
                LoopExpr::parser(statement.clone(), expr.clone()).spanned().map(Self::Loop),
                IfExpr::parser(statement.clone(), expr.clone()).spanned().map(Self::If),
                BlockExpr::parser(statement.clone()).spanned().map(Self::Block),
                AssignmentExpr::parser(expr.clone(), statement).spanned().map(Self::Assignment),
                MathExpr::parser(expr).spanned().map(Self::Math),
            ))
        })
    }
}

#[cfg(test)]
#[path = "test/test_expr.rs"]
mod test;
