use std::ops::RangeInclusive;

use chumsky::Parser;
use chumsky::error::Rich;
use chumsky::input::IterInput;
use chumsky::span::SimpleSpan;
use chumsky::span::SimpleSpanned;
use chumsky::span::Spanned;

use crate::ast::ASTNode;
use crate::ast::BlockExpr;
use crate::ast::Literal;
use crate::ast::LiteralExpr;
use crate::ast::ParsedType;
use crate::ast::ParsedTypeEnum;
use crate::ast::PrimaryExpr;
use crate::ast::VarExpr;
use crate::ast::expr::BinaryExpr;
use crate::ast::expr::BinaryOperator;
use crate::ast::expr::Expr;
use crate::ast::expr::MathExpr;
use crate::ast::expr::UnaryExpr;
use crate::ast::expr::UnaryOperator;
use crate::lexer::Position;
use crate::lexer::Token;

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
pub fn parse_node(tokens: Vec<Token>) -> Result<ASTNode, Errors> {
    let (input, _) = input(tokens.into_iter());
    ASTNode::parser().parse(input).into_result()
}

/// Parses `tokens` with the expression parser.
pub fn parse_expr(tokens: Vec<Token>) -> Result<Expr, Errors> {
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

/// Spans a node.
pub fn node<T>(inner: T, range: RangeInclusive<usize>) -> SimpleSpanned<T, Position> {
    sp(inner, range)
}

pub fn boxed<T>(spanned: SimpleSpanned<T, Position>) -> SimpleSpanned<Box<T>, Position> {
    Spanned { inner: Box::new(spanned.inner), span: spanned.span }
}

fn join(start: SimpleSpan<Position>, end: SimpleSpan<Position>) -> SimpleSpan<Position> {
    SimpleSpan { start: start.start, end: end.end, context: () }
}

pub fn primary(primary: PrimaryExpr, range: RangeInclusive<usize>) -> SimpleSpanned<Expr, Position> {
    sp(Expr::Math(sp(MathExpr::Primary(sp(primary, range.clone())), range.clone())), range)
}

/// The math expression inside an `Expr::Math`, for building operands.
fn math(expr: SimpleSpanned<Expr, Position>) -> SimpleSpanned<MathExpr, Position> {
    match expr.inner {
        Expr::Math(math) => math,
        other => panic!("not a math expression: {other:?}"),
    }
}

pub fn literal(value: Literal, i: usize) -> SimpleSpanned<LiteralExpr, Position> {
    sp(LiteralExpr { value: sp(value, i..=i), parsed_type: None }, i..=i)
}

pub fn int(value: u64, i: usize) -> SimpleSpanned<Expr, Position> {
    primary(PrimaryExpr::Literal(literal(Literal::Int(value), i)), i..=i)
}

pub fn var_expr(name: &str, i: usize) -> SimpleSpanned<VarExpr, Position> {
    node(VarExpr { name: sp(name.to_string(), i..=i), id: None, parsed_type: None }, i..=i)
}

pub fn var(name: &str, i: usize) -> SimpleSpanned<Expr, Position> {
    primary(PrimaryExpr::Var(var_expr(name, i)), i..=i)
}

pub fn parens(inner: SimpleSpanned<Expr, Position>, range: RangeInclusive<usize>) -> SimpleSpanned<Expr, Position> {
    primary(PrimaryExpr::Parens(boxed(inner)), range)
}

pub fn binary(
    left: SimpleSpanned<Expr, Position>,
    operator: BinaryOperator,
    op: usize,
    right: SimpleSpanned<Expr, Position>,
) -> SimpleSpanned<Expr, Position> {
    let span = join(left.span, right.span);
    let binary = BinaryExpr { left: boxed(math(left)), operator: sp(operator, op..=op), right: boxed(math(right)), parsed_type: None };
    Spanned { inner: Expr::Math(Spanned { inner: MathExpr::Binary(Spanned { inner: binary, span }), span }), span }
}

pub fn unary(operator: UnaryOperator, op: usize, expr: SimpleSpanned<Expr, Position>) -> SimpleSpanned<Expr, Position> {
    let span = join(span_of(op..=op), expr.span);
    let unary = UnaryExpr { operator: sp(operator, op..=op), expr: boxed(math(expr)), parsed_type: None };
    Spanned { inner: Expr::Math(Spanned { inner: MathExpr::Unary(Spanned { inner: unary, span }), span }), span }
}

pub fn block(statements: Vec<SimpleSpanned<ASTNode, Position>>, range: RangeInclusive<usize>) -> SimpleSpanned<BlockExpr, Position> {
    node(BlockExpr { statements, parsed_type: None }, range)
}

pub fn block_expr(statements: Vec<SimpleSpanned<ASTNode, Position>>, range: RangeInclusive<usize>) -> SimpleSpanned<Expr, Position> {
    sp(Expr::Block(block(statements, range.clone())), range)
}

/// A statement inside a block: its span runs on through its `;` at token index `semicolon`.
pub fn statement(node: SimpleSpanned<ASTNode, Position>, semicolon: usize) -> SimpleSpanned<ASTNode, Position> {
    Spanned { span: join(node.span, span_of(semicolon..=semicolon)), inner: node.inner }
}

/// Wraps an expression as an `ASTNode::Expr` with the same span.
pub fn expr_node(expr: SimpleSpanned<Expr, Position>) -> SimpleSpanned<ASTNode, Position> {
    Spanned { span: expr.span, inner: ASTNode::Expr(expr) }
}

pub fn parsed_type(parsed_type: ParsedTypeEnum, i: usize) -> SimpleSpanned<ParsedType, Position> {
    sp(ParsedType { parsed_type: sp(parsed_type, i..=i) }, i..=i)
}
