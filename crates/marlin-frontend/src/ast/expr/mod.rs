// =============================================================================
// Copyright (C) 2027 Sam Peterson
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

mod block_expr;
mod call_expr;
mod if_expr;
mod literal_expr;
mod loop_expr;
mod struct_literal;
mod var_expr;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

pub use block_expr::BlockExpr;
pub use call_expr::CallExpr;
pub use if_expr::IfExpr;
pub use literal_expr::Literal;
pub use literal_expr::LiteralExpr;
pub use loop_expr::LoopExpr;
pub use struct_literal::StructLiteral;
pub use var_expr::VarExpr;

use std::fmt::Debug;

use chumsky::input::IterInput;
use chumsky::input::MapExtra;
use chumsky::pratt::*;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;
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

use crate::ast::ParsedType;
use crate::ast::TokenIter;
use crate::ast::statement::Statement;
#[cfg(test)]
use crate::ast::test_utils::rand_identifier;
#[cfg(test)]
use crate::ast::test_utils::zero_spanned;
use crate::lexer::Position;
use crate::lexer::Token;
use crate::tree;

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
}

/// AST node for a binary expression.
pub type BinaryExpr = tree::BinaryExpr<Expr>;

/// A unary operator that maps a value to a value. `*` and `&` are variants of `Expr` instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(VariantArray))]
pub enum UnaryOperator {
    Not,
    Negative,
    BitwiseNot,
}

/// AST node for a unary expression.
pub type UnaryExpr = tree::UnaryExpr<Expr>;

/// AST node for an index expression.
pub type IndexExpr = tree::IndexExpr<Expr, Expr>;

/// AST node for a cast expression.
pub type CastExpr = tree::CastExpr<Expr, ParsedType>;

/// AST node for an assignment expression.
pub type AssignmentExpr = tree::AssignmentExpr<Expr, Expr>;

#[derive(Clone, Debug, PartialEq)]
pub struct FieldExpr {
    pub expr: SimpleSpanned<Box<Expr>, Position>,
    pub field_name: SimpleSpanned<String, Position>,
}

/// AST node for an expression.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(ExprKind), derive(VariantArray)))]
pub enum Expr {
    Assignment(SimpleSpanned<AssignmentExpr, Position>),
    Binary(SimpleSpanned<BinaryExpr, Position>),
    Unary(SimpleSpanned<UnaryExpr, Position>),
    Deref(SimpleSpanned<Box<Expr>, Position>),
    AddressOf(SimpleSpanned<Box<Expr>, Position>),
    Index(SimpleSpanned<IndexExpr, Position>),
    Field(SimpleSpanned<FieldExpr, Position>),
    Cast(SimpleSpanned<CastExpr, Position>),
    Primary(SimpleSpanned<PrimaryExpr, Position>),
}

/// AST node for a primary expression.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(test, derive(EnumDiscriminants))]
#[cfg_attr(test, strum_discriminants(name(PrimaryExprKind), derive(VariantArray)))]
pub enum PrimaryExpr {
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

impl From<BinaryOperator> for Token {
    /// Converts a binary operator to its token.
    ///
    /// # Arguments
    /// - `value`: the operator.
    fn from(value: BinaryOperator) -> Self {
        match value {
            BinaryOperator::Plus => Token::Plus,
            BinaryOperator::Minus => Token::Minus,
            BinaryOperator::Times => Token::Star,
            BinaryOperator::Divide => Token::Slash,
            BinaryOperator::Greater => Token::Greater,
            BinaryOperator::GreaterEqual => Token::GreaterEqual,
            BinaryOperator::Less => Token::Less,
            BinaryOperator::LessEqual => Token::LessEqual,
            BinaryOperator::Equal => Token::Equal,
            BinaryOperator::NotEqual => Token::NotEqual,
            BinaryOperator::And => Token::And,
            BinaryOperator::Or => Token::Or,
            BinaryOperator::BitwiseOr => Token::Bar,
            BinaryOperator::BitwiseAnd => Token::Ampersand,
            BinaryOperator::BitwiseXor => Token::Carat,
            BinaryOperator::Modulo => Token::Percentage,
            BinaryOperator::LeftShift => Token::LeftShift,
            BinaryOperator::RightShift => Token::RightShift,
        }
    }
}

impl From<UnaryOperator> for Token {
    /// Converts a unary operator to its token.
    ///
    /// # Arguments
    /// - `value`: the operator.
    fn from(value: UnaryOperator) -> Self {
        match value {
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
        let assignment = AssignmentExpr { assignee, expr };
        Spanned {
            inner: Box::new(Expr::Assignment(Spanned { inner: assignment, span })),
            span,
        }
    }

    /// Builds the node for a binary expression, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `left`: the left operand.
    /// - `operator`: the operator.
    /// - `right`: the right operand.
    /// - `extra`: gives the span of the whole expression.
    fn fold_binary<'src, I: TokenIter<'src>>(
        left: SimpleSpanned<Box<Expr>, Position>,
        operator: SimpleSpanned<BinaryOperator, Position>,
        right: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let binary = BinaryExpr { left, operator, right };
        Spanned {
            inner: Box::new(Expr::Binary(Spanned { inner: binary, span })),
            span,
        }
    }

    /// Builds the node for a unary expression, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `operator`: the operator.
    /// - `expr`: the operand.
    /// - `extra`: gives the span of the whole expression.
    fn fold_unary_prefix<'src, I: TokenIter<'src>>(
        operator: SimpleSpanned<UnaryOperator, Position>,
        expr: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let unary = UnaryExpr { operator, expr };
        Spanned {
            inner: Box::new(Expr::Unary(Spanned { inner: unary, span })),
            span,
        }
    }

    /// Builds the node for a dereference, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `_`: the `*`.
    /// - `expr`: the operand.
    /// - `extra`: gives the span of the whole expression.
    fn fold_deref<'src, I: TokenIter<'src>>(
        _: Token,
        expr: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        Spanned {
            inner: Box::new(Expr::Deref(Spanned { inner: expr.inner, span })),
            span,
        }
    }

    /// Builds the node for taking an address, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `_`: the `&`.
    /// - `expr`: the operand.
    /// - `extra`: gives the span of the whole expression.
    fn fold_address_of<'src, I: TokenIter<'src>>(
        _: Token,
        expr: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        Spanned {
            inner: Box::new(Expr::AddressOf(Spanned { inner: expr.inner, span })),
            span,
        }
    }

    /// Builds the node for an index, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `base`: the expression being indexed.
    /// - `index`: the expression in the brackets.
    /// - `extra`: gives the span of the whole expression.
    fn fold_index<'src, I: TokenIter<'src>>(
        base: SimpleSpanned<Box<Expr>, Position>,
        index: SimpleSpanned<Box<Expr>, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let index = IndexExpr { base, index };
        Spanned {
            inner: Box::new(Expr::Index(Spanned { inner: index, span })),
            span,
        }
    }

    fn fold_field<'src, I: TokenIter<'src>>(
        expr: SimpleSpanned<Box<Expr>, Position>,
        field_name: SimpleSpanned<String, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let field = FieldExpr { expr, field_name };
        Spanned {
            inner: Box::new(Expr::Field(Spanned { inner: field, span })),
            span,
        }
    }

    /// Builds the node for a cast, for the pratt parser in `parser`.
    ///
    /// # Arguments
    /// - `expr`: the expression being cast.
    /// - `cast_ty`: the type after the `as`.
    /// - `extra`: gives the span of the whole expression.
    fn fold_cast<'src, I: TokenIter<'src>>(
        expr: SimpleSpanned<Box<Expr>, Position>,
        cast_ty: SimpleSpanned<ParsedType, Position>,
        extra: &mut FoldExtra<'src, '_, I>,
    ) -> SimpleSpanned<Box<Expr>, Position> {
        let span = extra.span();
        let cast = CastExpr { expr, cast_ty };
        Spanned {
            inner: Box::new(Expr::Cast(Spanned { inner: cast, span })),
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
    /// product    = cast ( ( "*" | "/" | "%" ) cast )* ;
    /// cast       = unary ( "as" ParsedType ( "[" Expr "]" )* )* ;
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
                        just(Token::Assignment).labelled("operator"),
                        Self::fold_assignment,
                    ),
                    infix(
                        Associativity::Left(1),
                        select! { Token::Or => BinaryOperator::Or }
                            .labelled("operator")
                            .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(2),
                        select! { Token::And => BinaryOperator::And }
                            .labelled("operator")
                            .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(3),
                        select! { Token::Bar => BinaryOperator::BitwiseOr }
                            .labelled("operator")
                            .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(4),
                        select! { Token::Carat => BinaryOperator::BitwiseXor }
                            .labelled("operator")
                            .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(5),
                        select! { Token::Ampersand => BinaryOperator::BitwiseAnd }
                            .labelled("operator")
                            .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(6),
                        select! {
                            Token::Equal => BinaryOperator::Equal,
                            Token::NotEqual => BinaryOperator::NotEqual,
                        }
                        .labelled("operator")
                        .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(7),
                        select! {
                            Token::Less => BinaryOperator::Less,
                            Token::LessEqual => BinaryOperator::LessEqual,
                            Token::Greater => BinaryOperator::Greater,
                            Token::GreaterEqual => BinaryOperator::GreaterEqual,
                        }
                        .labelled("operator")
                        .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(8),
                        select! {
                            Token::LeftShift => BinaryOperator::LeftShift,
                            Token::RightShift => BinaryOperator::RightShift,
                        }
                        .labelled("operator")
                        .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(9),
                        select! {
                            Token::Plus => BinaryOperator::Plus,
                            Token::Minus => BinaryOperator::Minus,
                        }
                        .labelled("operator")
                        .spanned(),
                        Self::fold_binary,
                    ),
                    infix(
                        Associativity::Left(10),
                        select! {
                            Token::Star => BinaryOperator::Times,
                            Token::Slash => BinaryOperator::Divide,
                            Token::Percentage => BinaryOperator::Modulo,
                        }
                        .labelled("operator")
                        .spanned(),
                        Self::fold_binary,
                    ),
                    postfix(
                        11,
                        just(Token::As)
                            .labelled("operator")
                            .ignore_then(ParsedType::parser().spanned()),
                        Self::fold_cast,
                    ),
                    prefix(
                        12,
                        select! {
                            Token::Not => UnaryOperator::Not,
                            Token::Minus => UnaryOperator::Negative,
                            Token::Tilda => UnaryOperator::BitwiseNot,
                        }
                        .labelled("expression")
                        .spanned(),
                        Self::fold_unary_prefix,
                    ),
                    prefix(
                        12,
                        just(Token::Star).labelled("expression"),
                        Self::fold_deref,
                    ),
                    prefix(
                        12,
                        just(Token::Ampersand).labelled("expression"),
                        Self::fold_address_of,
                    ),
                    postfix(
                        13,
                        expr.map(Box::new)
                            .spanned()
                            .delimited_by(
                                just(Token::LeftSquare).labelled("operator"),
                                just(Token::RightSquare),
                            ),
                        Self::fold_index,
                    ),
                    postfix(
                        13,
                        just(Token::Dot)
                            .labelled("operator")
                            .ignore_then(
                                select! { Token::Identifier(identifier) => identifier}
                                    .labelled("identifier")
                                    .spanned(),
                            ),
                        Self::fold_field,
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
    /// PrimaryExpr = LoopExpr | IfExpr | BlockExpr | LiteralExpr | CallExpr | VarExpr | "(" Expr ")" ;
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
            LiteralExpr::parser(expr.clone())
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
        .labelled("expression")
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
        Self {
            // left-associative, so only the left operand can be at the same level without parentheses
            left: Expr::random_operand(rng, depth, precedence),
            operator: zero_spanned(operator),
            right: Expr::random_operand(rng, depth, precedence + 1),
        }
    }

    /// Appends the tokens of the expression.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.left.inner.into_tokens(tokens);
        tokens.push(self.operator.inner.into());
        self.right.inner.into_tokens(tokens);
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
            expr: Expr::random_operand(rng, depth, 12),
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
impl IndexExpr {
    /// Generates a random index.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            base: Expr::random_operand(rng, depth, 13),
            // the brackets delimit it, so it never needs parentheses
            index: Expr::random_operand(rng, depth, 0),
        }
    }

    /// Appends the tokens of the index.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.base.inner.into_tokens(tokens);
        tokens.push(Token::LeftSquare);
        self.index.inner.into_tokens(tokens);
        tokens.push(Token::RightSquare);
    }
}

#[cfg(test)]
impl FieldExpr {
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            expr: Expr::random_operand(rng, depth, 13),
            field_name: zero_spanned(rand_identifier(rng)),
        }
    }

    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.expr.inner.into_tokens(tokens);
        tokens.push(Token::Dot);
        tokens.push(Token::Identifier(self.field_name.inner));
    }
}

#[cfg(test)]
impl CastExpr {
    /// Generates a random cast.
    ///
    /// # Arguments
    /// - `rng`: the source of randomness.
    /// - `depth`: how deeply the expressions in it may nest.
    pub fn random(rng: &mut StdRng, depth: u32) -> Self {
        Self {
            expr: Expr::random_operand(rng, depth, 11),
            cast_ty: zero_spanned(ParsedType::random(rng)),
        }
    }

    /// Appends the tokens of the cast.
    ///
    /// # Arguments
    /// - `tokens`: the list to append to.
    pub fn into_tokens(self, tokens: &mut Vec<Token>) {
        self.expr.inner.into_tokens(tokens);
        tokens.push(Token::As);
        self.cast_ty.inner.into_tokens(tokens);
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
            ExprKind::Deref => Self::Deref(Self::random_operand(rng, inner, 12)),
            ExprKind::AddressOf => Self::AddressOf(Self::random_operand(rng, inner, 12)),
            ExprKind::Index => Self::Index(zero_spanned(IndexExpr::random(rng, inner))),
            ExprKind::Field => Self::Field(zero_spanned(FieldExpr::random(rng, inner))),
            ExprKind::Cast => Self::Cast(zero_spanned(CastExpr::random(rng, inner))),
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
            Self::Deref(expr) => {
                tokens.push(Token::Star);
                expr.inner.into_tokens(tokens);
            }
            Self::AddressOf(expr) => {
                tokens.push(Token::Ampersand);
                expr.inner.into_tokens(tokens);
            }
            Self::Index(index) => index.inner.into_tokens(tokens),
            Self::Field(field) => field.inner.into_tokens(tokens),
            Self::Cast(cast) => cast.inner.into_tokens(tokens),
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
            Self::Cast(_) => 11,
            Self::Unary(_) | Self::Deref(_) | Self::AddressOf(_) => 12,
            Self::Index(_) => 13,
            Self::Field(_) => 13,
            Self::Primary(_) => 14,
        }
    }
}

#[cfg(test)]
impl PrimaryExprKind {
    /// Whether this kind of expression has no expressions or statements inside it.
    fn is_leaf(self) -> bool {
        match self {
            Self::Literal | Self::Var => true,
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
            PrimaryExprKind::Literal => {
                Self::Literal(zero_spanned(LiteralExpr::random(rng, depth)))
            }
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
