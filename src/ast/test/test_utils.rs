use std::ops::{RangeInclusive};

use chumsky::{Parser, error::Rich, input::IterInput, span::{SimpleSpan, SimpleSpanned, Spanned}};

use crate::{ast::{ASTNode, BlockExpr, LiteralExpr, Literal, ParsedType, ParsedTypeEnum, PrimaryExpr, RawBinaryExpr, RawBlockExpr, RawUnaryExpr, RawVarExpr, VarExpr, expr::{BinaryExpr, BinaryOperator, Expr, UnaryExpr, UnaryOperator}}, compiler::visit::Parsed, lexer::{Position, Token}};

pub type Errors = Vec<Rich<'static, Token, SimpleSpan<Position>>>;

/// Span covering the tokens at indices `range` (each token `i` is given the span `0:i-0:i`).
pub fn span_of(range: RangeInclusive<usize>) -> SimpleSpan<Position> {
    SimpleSpan {
        start: Position::new(0, *range.start()),
        end: Position::new(0, *range.end()),
        context: ()
    }
}

pub fn input(tokens: impl Iterator<Item = Token> + Clone) -> (
    IterInput<impl Iterator<Item = (Token, SimpleSpan<Position>)> + Clone, SimpleSpan<Position>>,
    impl Fn(RangeInclusive<usize>) -> SimpleSpan<Position>
 ) {
    let iter = tokens.enumerate().map(move |(i, token)| (token, span_of(i..=i)));

    let eoi = SimpleSpan {
        start: Position::new(1, 0),
        end: Position::new(1, 0),
        context: ()
    };

    (IterInput::new(iter, eoi), span_of)
}

/// Parses `tokens` with the root statement parser.
pub fn parse_node(tokens: Vec<Token>) -> Result<ASTNode<Parsed>, Errors> {
    let (input, _) = input(tokens.into_iter());
    ASTNode::parser().parse(input).into_result()
}

/// Parses `tokens` with the expression parser.
pub fn parse_expr(tokens: Vec<Token>) -> Result<Expr<Parsed>, Errors> {
    let (input, _) = input(tokens.into_iter());
    Expr::parser(ASTNode::parser()).parse(input).into_result()
}

pub fn ident(name: &str) -> Token {
    Token::Identifier(name.to_string())
}

// ---- expected tree builders ----
// every builder takes token indices and produces the fully spanned subtree the parser should produce

pub fn sp<T>(inner: T, range: RangeInclusive<usize>) -> SimpleSpanned<T, Position> {
    Spanned { inner, span: span_of(range) }
}

/// Wraps a raw node in its phase-typed wrapper and spans it.
pub fn node<W: From<R>, R>(raw: R, range: RangeInclusive<usize>) -> SimpleSpanned<W, Position> {
    sp(W::from(raw), range)
}

pub fn boxed<T>(spanned: SimpleSpanned<T, Position>) -> SimpleSpanned<Box<T>, Position> {
    Spanned { inner: Box::new(spanned.inner), span: spanned.span }
}

fn join(start: SimpleSpan<Position>, end: SimpleSpan<Position>) -> SimpleSpan<Position> {
    SimpleSpan { start: start.start, end: end.end, context: () }
}

pub fn primary(primary: PrimaryExpr<Parsed>, range: RangeInclusive<usize>) -> SimpleSpanned<Expr<Parsed>, Position> {
    sp(Expr::Primary(sp(primary, range.clone())), range)
}

pub fn literal(value: Literal, i: usize) -> SimpleSpanned<LiteralExpr, Position> {
    sp(LiteralExpr { value: sp(value, i..=i) }, i..=i)
}

pub fn int(value: u64, i: usize) -> SimpleSpanned<Expr<Parsed>, Position> {
    primary(PrimaryExpr::Literal(literal(Literal::Int(value), i)), i..=i)
}

pub fn var_expr(name: &str, i: usize) -> SimpleSpanned<VarExpr<Parsed>, Position> {
    node(RawVarExpr::new(sp(name.to_string(), i..=i)), i..=i)
}

pub fn var(name: &str, i: usize) -> SimpleSpanned<Expr<Parsed>, Position> {
    primary(PrimaryExpr::Var(var_expr(name, i)), i..=i)
}

pub fn parens(inner: SimpleSpanned<Expr<Parsed>, Position>, range: RangeInclusive<usize>) -> SimpleSpanned<Expr<Parsed>, Position> {
    primary(PrimaryExpr::Parens(boxed(inner)), range)
}

pub fn binary(
    left: SimpleSpanned<Expr<Parsed>, Position>,
    operator: BinaryOperator,
    op: usize,
    right: SimpleSpanned<Expr<Parsed>, Position>,
) -> SimpleSpanned<Expr<Parsed>, Position> {
    let span = join(left.span, right.span);
    let binary = BinaryExpr::from(RawBinaryExpr { left: boxed(left), operator: sp(operator, op..=op), right: boxed(right) });
    Spanned { inner: Expr::Binary(Spanned { inner: binary, span }), span }
}

pub fn unary(operator: UnaryOperator, op: usize, expr: SimpleSpanned<Expr<Parsed>, Position>) -> SimpleSpanned<Expr<Parsed>, Position> {
    let span = join(span_of(op..=op), expr.span);
    let unary = UnaryExpr::from(RawUnaryExpr { operator: sp(operator, op..=op), expr: boxed(expr) });
    Spanned { inner: Expr::Unary(Spanned { inner: unary, span }), span }
}

pub fn block(statements: Vec<SimpleSpanned<ASTNode<Parsed>, Position>>, range: RangeInclusive<usize>) -> SimpleSpanned<BlockExpr<Parsed>, Position> {
    node(RawBlockExpr { statements }, range)
}

pub fn block_expr(statements: Vec<SimpleSpanned<ASTNode<Parsed>, Position>>, range: RangeInclusive<usize>) -> SimpleSpanned<Expr<Parsed>, Position> {
    primary(PrimaryExpr::Block(block(statements, range.clone())), range)
}

/// Wraps an expression as an `ASTNode::Expr` with the same span.
pub fn expr_node(expr: SimpleSpanned<Expr<Parsed>, Position>) -> SimpleSpanned<ASTNode<Parsed>, Position> {
    Spanned { span: expr.span, inner: ASTNode::Expr(expr) }
}

pub fn parsed_type(parsed_type: ParsedTypeEnum, i: usize) -> SimpleSpanned<ParsedType, Position> {
    sp(ParsedType { parsed_type: sp(parsed_type, i..=i) }, i..=i)
}
