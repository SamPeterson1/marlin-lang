// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Expressions: operators, their precedence, and the primaries they apply to.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

mod alloc_expr;
mod block_expr;
mod call_expr;
mod if_expr;
mod literal_expr;
mod loop_expr;
mod var_expr;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

pub use alloc_expr::AllocExpr;
pub use block_expr::BlockExpr;
pub use call_expr::CallExpr;
pub use if_expr::IfExpr;
pub use literal_expr::Literal;
pub use literal_expr::LiteralExpr;
pub use loop_expr::LoopExpr;
pub use var_expr::VarExpr;
pub use var_expr::VarId;

use std::fmt::Debug;

use chumsky::extra::ParserExtra;
use chumsky::input::MapExtra;
use chumsky::pratt::*;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::TokenIter;
use crate::ast::statement::Statement;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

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

#[derive(Clone, Debug, PartialEq)]
pub struct BinaryExpr {
    pub left: SimpleSpanned<Box<Expr>, Position>,
    pub operator: SimpleSpanned<BinaryOperator, Position>,
    pub right: SimpleSpanned<Box<Expr>, Position>,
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

#[derive(Clone, Debug, PartialEq)]
pub struct UnaryExpr {
    pub operator: SimpleSpanned<UnaryOperator, Position>,
    pub expr: SimpleSpanned<Box<Expr>, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssignmentExpr {
    pub assignee: SimpleSpanned<Box<Expr>, Position>,
    pub expr: SimpleSpanned<Box<Expr>, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Assignment(SimpleSpanned<AssignmentExpr, Position>),
    Binary(SimpleSpanned<BinaryExpr, Position>),
    Unary(SimpleSpanned<UnaryExpr, Position>),
    Primary(SimpleSpanned<PrimaryExpr, Position>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum PrimaryExpr {
    Alloc(SimpleSpanned<AllocExpr, Position>),
    Literal(SimpleSpanned<LiteralExpr, Position>),
    Call(SimpleSpanned<CallExpr, Position>),
    Var(SimpleSpanned<VarExpr, Position>),
    Parens(SimpleSpanned<Box<Expr>, Position>),
    Loop(SimpleSpanned<LoopExpr, Position>),
    If(SimpleSpanned<IfExpr, Position>),
    Block(SimpleSpanned<BlockExpr, Position>),
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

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

impl TryFrom<Token> for UnaryOperator {
    type Error = ();

    fn try_from(value: Token) -> Result<Self, Self::Error> {
        match value {
            Token::Star => Ok(UnaryOperator::Deref),
            Token::Ampersand => Ok(UnaryOperator::AddressOf),
            Token::Not => Ok(UnaryOperator::Not),
            Token::Minus => Ok(UnaryOperator::Negative),
            Token::Tilda => Ok(UnaryOperator::BitwiseNot),
            _ => Err(()),
        }
    }
}

impl Expr {
    pub fn parser<'src, I: TokenIter<'src>>(statement: parser!(Statement)) -> parser!(Self) {
        // operator parsers output `Spanned<Token>` so the operator's own span can be stored
        fn fold_binary<'src, I, E>() -> impl Fn(
            Spanned<Expr, I::Span>,
            Spanned<Token, I::Span>,
            Spanned<Expr, I::Span>,
            &mut MapExtra<'src, '_, I, E>,
        ) -> Spanned<Expr, I::Span>
        + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |left, op, right, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let binary = BinaryExpr {
                    left: Spanned { inner: Box::new(left.inner), span: left.span },
                    operator,
                    right: Spanned { inner: Box::new(right.inner), span: right.span },
                    ty: None,
                };
                Spanned { inner: Expr::Binary(Spanned { inner: binary, span }), span }
            }
        }

        fn fold_assignment<'src, I, E>() -> impl Fn(
            Spanned<Expr, I::Span>,
            Token,
            Spanned<Expr, I::Span>,
            &mut MapExtra<'src, '_, I, E>,
        ) -> Spanned<Expr, I::Span>
        + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |assignee, _, expr, extra| {
                let span = extra.span();
                let assignment = AssignmentExpr {
                    assignee: Spanned { inner: Box::new(assignee.inner), span: assignee.span },
                    expr: Spanned { inner: Box::new(expr.inner), span: expr.span },
                    ty: None,
                };
                Spanned {
                    inner: Expr::Assignment(Spanned { inner: assignment, span }),
                    span,
                }
            }
        }

        fn fold_unary_prefix<'src, I, E>() -> impl Fn(
            Spanned<Token, I::Span>,
            Spanned<Expr, I::Span>,
            &mut MapExtra<'src, '_, I, E>,
        ) -> Spanned<Expr, I::Span>
        + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |op, expr, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let unary = UnaryExpr {
                    operator,
                    expr: Spanned { inner: Box::new(expr.inner), span: expr.span },
                    ty: None,
                };
                Spanned { inner: Expr::Unary(Spanned { inner: unary, span }), span }
            }
        }

        fn fold_unary_postfix<'src, I, E>() -> impl Fn(
            Spanned<Expr, I::Span>,
            Spanned<Token, I::Span>,
            &mut MapExtra<'src, '_, I, E>,
        ) -> Spanned<Expr, I::Span>
        + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |expr, op, extra| {
                let span = extra.span();
                let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
                let unary = UnaryExpr {
                    operator,
                    expr: Spanned { inner: Box::new(expr.inner), span: expr.span },
                    ty: None,
                };
                Spanned { inner: Expr::Unary(Spanned { inner: unary, span }), span }
            }
        }

        // a[i] is sugar for *(a + i)
        fn fold_index<'src, I, E>() -> impl Fn(
            Spanned<Expr, I::Span>,
            Spanned<SimpleSpanned<Box<Expr>, Position>, I::Span>,
            &mut MapExtra<'src, '_, I, E>,
        ) -> Spanned<Expr, I::Span>
        + Clone
        where
            I: Input<'src, Span = SimpleSpan<Position>>,
            E: ParserExtra<'src, I>,
        {
            move |base, index, extra| {
                let span = extra.span();
                let brackets = index.span;
                let index = index.inner;
                let sum = BinaryExpr {
                    left: Spanned { inner: Box::new(base.inner), span: base.span },
                    operator: Spanned { inner: BinaryOperator::Plus, span: brackets },
                    right: index,
                    ty: None,
                };
                let deref = UnaryExpr {
                    operator: Spanned { inner: UnaryOperator::Deref, span: brackets },
                    expr: Spanned {
                        inner: Box::new(Expr::Binary(Spanned { inner: sum, span })),
                        span,
                    },
                    ty: None,
                };
                Spanned { inner: Expr::Unary(Spanned { inner: deref, span }), span }
            }
        }

        recursive(|expr| {
            PrimaryExpr::parser(statement, expr.clone())
                .spanned()
                .map(Expr::Primary)
                .spanned()
                .pratt((
                    // lowest precedence and right-associative, so x = y = a + b is x = (y = (a + b))
                    infix(
                        Associativity::Right(0),
                        just(Token::Assignment),
                        fold_assignment(),
                    ),
                    infix(
                        Associativity::Left(1),
                        just(Token::Or).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(2),
                        just(Token::And).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(3),
                        just(Token::Bar).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(4),
                        just(Token::Carat).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(5),
                        just(Token::Ampersand).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(6),
                        one_of([Token::Equal, Token::NotEqual]).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(7),
                        one_of([
                            Token::Less,
                            Token::LessEqual,
                            Token::Greater,
                            Token::GreaterEqual,
                        ])
                        .spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(8),
                        one_of([Token::LeftShift, Token::RightShift]).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(9),
                        one_of([Token::Plus, Token::Minus]).spanned(),
                        fold_binary(),
                    ),
                    infix(
                        Associativity::Left(10),
                        one_of([Token::Star, Token::Slash, Token::Percentage]).spanned(),
                        fold_binary(),
                    ),
                    prefix(
                        11,
                        one_of(&[
                            Token::Star,
                            Token::Ampersand,
                            Token::Not,
                            Token::Minus,
                            Token::Tilda,
                        ])
                        .spanned(),
                        fold_unary_prefix(),
                    ),
                    // binds tighter than the prefixes, so *p[1] is *(p[1]) and &p[1] is &(p[1])
                    postfix(
                        12,
                        expr.map(Box::new)
                            .spanned()
                            .delimited_by(just(Token::LeftSquare), just(Token::RightSquare))
                            .spanned(),
                        fold_index(),
                    ),
                ))
                .map(|expr: SimpleSpanned<Expr, Position>| expr.inner)
        })
    }
}

impl PrimaryExpr {
    pub fn parser<'src, I: TokenIter<'src>>(
        statement: parser!(Statement),
        expr: parser!(Expr),
    ) -> parser!(Self) {
        choice((
            LoopExpr::parser(statement.clone(), expr.clone())
                .spanned()
                .map(Self::Loop),
            IfExpr::parser(statement.clone(), expr.clone())
                .spanned()
                .map(Self::If),
            BlockExpr::parser(statement)
                .spanned()
                .map(Self::Block),
            AllocExpr::parser()
                .spanned()
                .map(Self::Alloc),
            LiteralExpr::parser()
                .spanned()
                .map(Self::Literal),
            CallExpr::parser(expr.clone())
                .spanned()
                .map(Self::Call),
            VarExpr::parser()
                .spanned()
                .map(Self::Var),
            expr.map(Box::new)
                .spanned()
                .delimited_by(just(Token::LeftParen), just(Token::RightParen))
                .map(Self::Parens),
        ))
        .labelled("primary expression")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
