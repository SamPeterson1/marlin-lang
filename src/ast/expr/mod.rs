// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Recursive pratt parser and AST node for expressions as combinations of primary expressions with operators.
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

use chumsky::input::IterInput;
use chumsky::input::MapExtra;
use chumsky::pratt::*;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;
use educe::Educe;
#[cfg(test)]
use rand::rngs::StdRng;
#[cfg(test)]
use rand::seq::IndexedRandom;
#[cfg(test)]
use rand::seq::IteratorRandom;
#[cfg(test)]
use strum::EnumDiscriminants;
#[cfg(test)]
use strum::VariantArray;

use crate::ast::TokenIter;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::ast::unfilled;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// A binary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(VariantArray))]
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
    Index,
}

/// AST node for a binary expression.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct BinaryExpr {
    /// The left operand.
    pub left: SimpleSpanned<Box<Expr>, Position>,
    /// The operator.
    pub operator: SimpleSpanned<BinaryOperator, Position>,
    /// The right operand.
    pub right: SimpleSpanned<Box<Expr>, Position>,
    /// Filled in by the type checker: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<ResolvedType>,
}

/// A unary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(VariantArray))]
pub enum UnaryOperator {
    Deref,
    AddressOf,
    Not,
    Negative,
    BitwiseNot,
}

/// AST node for a unary expression.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct UnaryExpr {
    /// The prefix operator.
    pub operator: SimpleSpanned<UnaryOperator, Position>,
    /// The operand.
    pub expr: SimpleSpanned<Box<Expr>, Position>,
    /// Filled in by the type checker: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<ResolvedType>,
}

/// AST node for an assignment expression.
#[derive(Clone, Debug, Educe)]
#[educe(PartialEq)]
pub struct AssignmentExpr {
    /// The place assigned to.
    pub assignee: SimpleSpanned<Box<Expr>, Position>,
    /// The value assigned.
    pub expr: SimpleSpanned<Box<Expr>, Position>,
    /// Filled in by the type checker: the type of this expression.
    #[educe(PartialEq(method(unfilled)))]
    pub ty: Option<ResolvedType>,
}

/// AST node for an expression.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(ExprKind), derive(VariantArray)))]
pub enum Expr {
    Assignment(SimpleSpanned<AssignmentExpr, Position>),
    Binary(SimpleSpanned<BinaryExpr, Position>),
    Unary(SimpleSpanned<UnaryExpr, Position>),
    Primary(SimpleSpanned<PrimaryExpr, Position>),
}

/// AST node for a primary expression.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(PrimaryExprKind), derive(VariantArray)))]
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

type FoldExtra<'src, 'b, I> = MapExtra<
    'src,
    'b,
    IterInput<I, SimpleSpan<Position>>,
    extra::Err<Rich<'src, Token, SimpleSpan<Position>>>,
>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl TryFrom<Token> for BinaryOperator {
    type Error = ();

    /// Converts an operator token to its binary operator.
    ///
    /// # Arguments
    /// - `value`: the token.
    ///
    /// # Returns
    /// The operator, or `Err` if the token isn't a binary operator. An index has no single token, so it is
    /// never returned.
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

    /// Converts an operator token to its unary operator.
    ///
    /// # Arguments
    /// - `value`: the token.
    ///
    /// # Returns
    /// The operator, or `Err` if the token isn't a unary operator.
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

#[cfg(test)]
impl TryFrom<BinaryOperator> for Token {
    type Error = ();

    /// Converts a binary operator to its token.
    ///
    /// # Arguments
    /// - `value`: the operator.
    ///
    /// # Returns
    /// The token, or `Err` for an index, which has no single token.
    fn try_from(value: BinaryOperator) -> Result<Self, Self::Error> {
        match value {
            BinaryOperator::Plus => Ok(Token::Plus),
            BinaryOperator::Minus => Ok(Token::Minus),
            BinaryOperator::Times => Ok(Token::Star),
            BinaryOperator::Divide => Ok(Token::Slash),
            BinaryOperator::Greater => Ok(Token::Greater),
            BinaryOperator::GreaterEqual => Ok(Token::GreaterEqual),
            BinaryOperator::Less => Ok(Token::Less),
            BinaryOperator::LessEqual => Ok(Token::LessEqual),
            BinaryOperator::Equal => Ok(Token::Equal),
            BinaryOperator::NotEqual => Ok(Token::NotEqual),
            BinaryOperator::And => Ok(Token::And),
            BinaryOperator::Or => Ok(Token::Or),
            BinaryOperator::BitwiseOr => Ok(Token::Bar),
            BinaryOperator::BitwiseAnd => Ok(Token::Ampersand),
            BinaryOperator::BitwiseXor => Ok(Token::Carat),
            BinaryOperator::Modulo => Ok(Token::Percentage),
            BinaryOperator::LeftShift => Ok(Token::LeftShift),
            BinaryOperator::RightShift => Ok(Token::RightShift),
            BinaryOperator::Index => Err(()),
        }
    }
}

#[cfg(test)]
impl From<UnaryOperator> for Token {
    /// Converts a unary operator to its token.
    ///
    /// # Arguments
    /// - `value`: the operator.
    fn from(value: UnaryOperator) -> Self {
        match value {
            UnaryOperator::Deref => Token::Star,
            UnaryOperator::AddressOf => Token::Ampersand,
            UnaryOperator::Not => Token::Not,
            UnaryOperator::Negative => Token::Minus,
            UnaryOperator::BitwiseNot => Token::Tilda,
        }
    }
}

impl Expr {
    /// Builds the node for an assignment, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `assignee`: the expression left of the `=`.
    /// - `_`: the `=`.
    /// - `expr`: the expression right of the `=`.
    /// - `extra`: gives the span of the whole assignment.
    fn fold_assignment<'src, I: TokenIter<'src>>(
        assignee: SimpleSpanned<Box<Expr>, Position>,
        _: Token,
        expr: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let assignment = AssignmentExpr { assignee, expr, ty: None };
        Spanned {
            inner: Box::new(Expr::Assignment(Spanned { inner: assignment, span })),
            span,
        }
    }

    /// Builds the node for a binary expression, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `left`: the left operand.
    /// - `op`: the operator's token.
    /// - `right`: the right operand.
    /// - `extra`: gives the span of the whole expression.
    ///
    /// # Panics
    /// If `op` isn't a binary operator.
    fn fold_binary<'src, I: TokenIter<'src>>(
        left: SimpleSpanned<Box<Expr>, Position>,
        op: SimpleSpanned<Token, Position>,
        right: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
        let binary = BinaryExpr { left, operator, right, ty: None };
        Spanned {
            inner: Box::new(Expr::Binary(Spanned { inner: binary, span })),
            span,
        }
    }

    /// Builds the node for a unary expression, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `op`: the operator's token.
    /// - `expr`: the operand.
    /// - `extra`: gives the span of the whole expression.
    ///
    /// # Panics
    /// If `op` isn't a unary operator.
    fn fold_unary_prefix<'src, I: TokenIter<'src>>(
        op: SimpleSpanned<Token, Position>,
        expr: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let operator = Spanned { inner: op.inner.try_into().unwrap(), span: op.span };
        let unary = UnaryExpr { operator, expr, ty: None };
        Spanned {
            inner: Box::new(Expr::Unary(Spanned { inner: unary, span })),
            span,
        }
    }

    /// Builds the node for an index, for the pratt parser in `parser`.
    ///
    /// `a[i]` is a binary `Index` of `a` by `i`, with the brackets as the operator's span.
    ///
    /// # Arguments
    /// - `base`: the expression being indexed.
    /// - `index`: the expression in the brackets, inside the span of the brackets.
    /// - `extra`: gives the span of the whole expression.
    fn fold_index<'src, I: TokenIter<'src>>(
        base: SimpleSpanned<Box<Expr>, Position>,
        index: SimpleSpanned<SimpleSpanned<Box<Expr>, Position>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let binary = BinaryExpr {
            left: base,
            operator: Spanned { inner: BinaryOperator::Index, span: index.span },
            right: index.inner,
            ty: None,
        };
        Spanned {
            inner: Box::new(Expr::Binary(Spanned { inner: binary, span })),
            span,
        }
    }

    /// Parses an expression. Each rule binds tighter than the one above it.
    ///
    /// Expr       = assignment ;
    /// assignment = or ( "=" assignment )? ;
    /// or         = and ( "or" and )* ;
    /// and        = bit_or ( "and" bit_or )* ;
    /// bit_or     = bit_xor ( "|" bit_xor )* ;
    /// bit_xor    = bit_and ( "^" bit_and )* ;
    /// bit_and    = equality ( "&" equality )* ;
    /// equality   = comparison ( ( "==" | "!=" ) comparison )* ;
    /// comparison = shift ( ( "<" | "<=" | ">" | ">=" ) shift )* ;
    /// shift      = sum ( ( "<<" | ">>" ) sum )* ;
    /// sum        = product ( ( "+" | "-" ) product )* ;
    /// product    = unary ( ( "*" | "/" | "%" ) unary )* ;
    /// unary      = ( "*" | "&" | "!" | "-" | "~" )* index ;
    /// index      = PrimaryExpr ( "[" Expr "]" )* ;
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside the loops, `if`s and blocks in the expression.
    pub fn parser<'src, I: TokenIter<'src>>(statement: parser!(Statement)) -> parser!(Self) {
        recursive(|expr| {
            PrimaryExpr::parser(statement, expr.clone())
                .spanned()
                .map(|primary| Box::new(Expr::Primary(primary)))
                .spanned()
                .pratt((
                    // lowest precedence and right-associative, so x = y = a + b is x = (y = (a + b))
                    infix(
                        Associativity::Right(0),
                        just(Token::Assignment),
                        Self::fold_assignment,
                    ),
                    infix(
                        Associativity::Left(1),
                        just(Token::Or).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(2),
                        just(Token::And).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(3),
                        just(Token::Bar).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(4),
                        just(Token::Carat).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(5),
                        just(Token::Ampersand).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(6),
                        one_of([Token::Equal, Token::NotEqual]).spanned(),
                        Self::fold_binary,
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
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(8),
                        one_of([Token::LeftShift, Token::RightShift]).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(9),
                        one_of([Token::Plus, Token::Minus]).spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(10),
                        one_of([Token::Star, Token::Slash, Token::Percentage]).spanned(),
                        Self::fold_binary,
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
                        Self::fold_unary_prefix,
                    ),
                    postfix(
                        12,
                        expr.map(Box::new)
                            .spanned()
                            .delimited_by(just(Token::LeftSquare), just(Token::RightSquare))
                            .spanned(),
                        Self::fold_index,
                    ),
                ))
                .map(|expr: SimpleSpanned<Box<Expr>, Position>| *expr.inner)
        })
    }
}

impl PrimaryExpr {
    /// Parses a primary expression.
    ///
    /// The alternatives are tried in order, so `f(x)` is a call, not a var.
    ///
    /// PrimaryExpr = LoopExpr | IfExpr | BlockExpr | AllocExpr | LiteralExpr | CallExpr | VarExpr | "(" Expr ")" ;
    ///
    /// # Arguments
    /// - `statement`: the statement parser, for the statements inside loops, `if`s and blocks.
    /// - `expr`: the expression parser, for the expressions inside calls, conditions and parentheses.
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
                .delimited_by(just(Token::LeftParen), just(Token::RightParen))
                .spanned()
                .map(Self::Parens),
        ))
    }
}

#[cfg(test)]
impl BinaryOperator {
    /// Generates a random operator.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        *Self::VARIANTS.choose(rng).unwrap()
    }

    /// How tightly the operator binds, on the same scale as `Expr::precedence`.
    fn precedence(&self) -> u32 {
        match self {
            Self::Or => 1,
            Self::And => 2,
            Self::BitwiseOr => 3,
            Self::BitwiseXor => 4,
            Self::BitwiseAnd => 5,
            Self::Equal | Self::NotEqual => 6,
            Self::Less | Self::LessEqual | Self::Greater | Self::GreaterEqual => 7,
            Self::LeftShift | Self::RightShift => 8,
            Self::Plus | Self::Minus => 9,
            Self::Times | Self::Divide | Self::Modulo => 10,
            Self::Index => 12,
        }
    }
}

#[cfg(test)]
impl BinaryExpr {
    /// Generates a random binary expression.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        let operator = BinaryOperator::random(rng);
        let precedence = operator.precedence();
        // left-associative, so only the left operand can be at the same level without parentheses
        let right_min = match operator {
            BinaryOperator::Index => 0,
            _ => precedence + 1,
        };
        Self {
            left: Expr::random_operand(rng, depth, precedence),
            operator: zero_spanned(operator),
            right: Expr::random_operand(rng, depth, right_min),
            ty: None,
        }
    }

    /// Appends the tokens of the expression.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.left.inner.into_tokens(tokens);
        match self.operator.inner {
            BinaryOperator::Index => {
                tokens.push(Token::LeftSquare);
                self.right.inner.into_tokens(tokens);
                tokens.push(Token::RightSquare);
            }
            operator => {
                tokens.push(operator.try_into().unwrap());
                self.right.inner.into_tokens(tokens);
            }
        }
    }
}

#[cfg(test)]
impl UnaryOperator {
    /// Generates a random operator.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    pub fn random(rng: &mut StdRng) -> Self {
        *Self::VARIANTS.choose(rng).unwrap()
    }
}

#[cfg(test)]
impl UnaryExpr {
    /// Generates a random unary expression.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            operator: zero_spanned(UnaryOperator::random(rng)),
            expr: Expr::random_operand(rng, depth, 11),
            ty: None,
        }
    }

    /// Appends the tokens of the expression.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        tokens.push(self.operator.inner.into());
        self.expr.inner.into_tokens(tokens);
    }
}

#[cfg(test)]
impl AssignmentExpr {
    /// Generates a random assignment.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            // right-associative, so only the right operand can be another assignment without parentheses
            assignee: Expr::random_operand(rng, depth, 1),
            expr: Expr::random_operand(rng, depth, 0),
            ty: None,
        }
    }

    /// Appends the tokens of the assignment.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.assignee.inner.into_tokens(tokens);
        tokens.push(Token::Assignment);
        self.expr.inner.into_tokens(tokens);
    }
}

#[cfg(test)]
impl Expr {
    /// Generates a random expression.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        // `inner` is the depth left for the expressions inside this one
        let Some(inner) = depth.checked_sub(1) else {
            return Self::Primary(zero_spanned(PrimaryExpr::random(rng, 0)));
        };
        match ExprKind::VARIANTS.choose(rng).unwrap() {
            ExprKind::Assignment => {
                Self::Assignment(zero_spanned(AssignmentExpr::random(rng, inner)))
            }
            ExprKind::Binary => Self::Binary(zero_spanned(BinaryExpr::random(rng, inner))),
            ExprKind::Unary => Self::Unary(zero_spanned(UnaryExpr::random(rng, inner))),
            ExprKind::Primary => Self::Primary(zero_spanned(PrimaryExpr::random(rng, inner))),
        }
    }

    /// Generates a random operand.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the operand may nest.
    /// - `min_precedence`: the loosest precedence the operand can have without parentheses.
    fn random_operand(
        rng: &mut StdRng,
        depth: u32,
        min_precedence: u32,
    ) -> SimpleSpanned<Box<Self>, Position> {
        Self::random(rng, depth).into_operand(min_precedence)
    }

    /// Makes the expression an operand, in parentheses if it needs them.
    ///
    /// Without them, it would be an AST that no source parses to.
    ///
    /// # Arguments
    /// - `min_precedence`: the loosest precedence the operand can have without parentheses.
    fn into_operand(self, min_precedence: u32) -> SimpleSpanned<Box<Self>, Position> {
        let needs_parens = self.precedence() < min_precedence;
        let expr = zero_spanned(Box::new(self));
        if needs_parens {
            zero_spanned(Box::new(Self::Primary(zero_spanned(PrimaryExpr::Parens(
                expr,
            )))))
        } else {
            expr
        }
    }

    /// Appends the tokens of the expression.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Assignment(assignment) => assignment.inner.into_tokens(tokens),
            Self::Binary(binary) => binary.inner.into_tokens(tokens),
            Self::Unary(unary) => unary.inner.into_tokens(tokens),
            Self::Primary(primary) => primary.inner.into_tokens(tokens),
        }
    }

    /// How tightly the expression binds, from 0 for the loosest.
    ///
    /// Kept separate from the levels in `parser`, so that the fuzz test notices if those change.
    fn precedence(&self) -> u32 {
        match self {
            Self::Assignment(_) => 0,
            Self::Binary(binary) => binary.operator.precedence(),
            Self::Unary(_) => 11,
            Self::Primary(_) => 13,
        }
    }
}

#[cfg(test)]
impl PrimaryExprKind {
    /// Whether this kind of expression has no expressions or statements inside it.
    fn is_leaf(self) -> bool {
        match self {
            Self::Alloc | Self::Literal | Self::Var => true,
            Self::Call | Self::Parens | Self::Loop | Self::If | Self::Block => false,
        }
    }
}

#[cfg(test)]
impl PrimaryExpr {
    /// Generates a random primary expression. At depth 0, it is always a leaf.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        let kind = PrimaryExprKind::VARIANTS
            .iter()
            .filter(|kind| depth > 0 || kind.is_leaf())
            .choose(rng)
            .unwrap();
        match kind {
            PrimaryExprKind::Alloc => Self::Alloc(zero_spanned(AllocExpr::random(rng))),
            PrimaryExprKind::Literal => Self::Literal(zero_spanned(LiteralExpr::random(rng))),
            PrimaryExprKind::Call => Self::Call(zero_spanned(CallExpr::random(rng, depth))),
            PrimaryExprKind::Var => Self::Var(zero_spanned(VarExpr::random(rng))),
            PrimaryExprKind::Parens => {
                Self::Parens(zero_spanned(Box::new(Expr::random(rng, depth))))
            }
            PrimaryExprKind::Loop => Self::Loop(zero_spanned(LoopExpr::random(rng, depth))),
            PrimaryExprKind::If => Self::If(zero_spanned(IfExpr::random(rng, depth))),
            PrimaryExprKind::Block => Self::Block(zero_spanned(BlockExpr::random(rng, depth))),
        }
    }

    /// Appends the tokens of the expression.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        match self {
            Self::Alloc(alloc) => alloc.inner.into_tokens(tokens),
            Self::Literal(literal) => literal.inner.into_tokens(tokens),
            Self::Call(call) => call.inner.into_tokens(tokens),
            Self::Var(var) => var.inner.into_tokens(tokens),
            Self::Parens(expr) => {
                tokens.push(Token::LeftParen);
                expr.inner.into_tokens(tokens);
                tokens.push(Token::RightParen);
            }
            Self::Loop(loop_expr) => loop_expr.inner.into_tokens(tokens),
            Self::If(if_expr) => if_expr.inner.into_tokens(tokens),
            Self::Block(block) => block.inner.into_tokens(tokens),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[path = "test/test_expr.rs"]
mod test;
