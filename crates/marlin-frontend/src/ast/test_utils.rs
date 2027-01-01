// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Helpers for the parser tests, with stubs to pass to a parser in place of its sub-parsers.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use std::vec::IntoIter;

use chumsky::error::RichPattern;
use chumsky::input::IterInput;
use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;
use rand::distr::SampleString;
use rand::distr::slice::Choose;
use rand::rngs::StdRng;

use crate::ast::BasicType;
use crate::ast::BlockExpr;
use crate::ast::Expr;
use crate::ast::ParsedType;
use crate::ast::PrimaryExpr;
use crate::ast::Statement;
use crate::ast::TokenIter;
use crate::ast::VarExpr;
use crate::lexer;
use crate::lexer::Position;
use crate::lexer::Token;
use crate::lexer::ZERO_SPAN;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// An error from any of the parsers.
pub type ParseError = Rich<'static, Token, SimpleSpan<Position>>;

/// The parser input that `parse` makes from a source string.
type Tokens = IterInput<IntoIter<(Token, SimpleSpan<Position>)>, SimpleSpan<Position>>;

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

/// How many characters a random identifier has.
const IDENTIFIER_LENGTH: usize = 6;

/// Wraps a value in a span on line 1.
///
/// # Arguments
/// - `inner`: the value.
/// - `start`: the column of its first character, from 1.
/// - `end`: the column of its last character, from 1.
pub fn at<T>(inner: T, start: usize, end: usize) -> SimpleSpanned<T, Position> {
    let span = SimpleSpan {
        start: Position { line: 0, char: start - 1 },
        end: Position { line: 0, char: end },
        context: (),
    };
    Spanned { inner, span }
}

/// Wraps a value in `ZERO_SPAN`.
///
/// # Arguments
/// - `inner`: the value.
pub fn zero_spanned<T>(inner: T) -> SimpleSpanned<T, Position> {
    Spanned { inner, span: ZERO_SPAN }
}

/// Lexes a whole source string.
///
/// # Arguments
/// - `source`: the source.
///
/// # Panics
/// If `source` has an invalid token.
pub fn lex(source: &str) -> Vec<(Token, SimpleSpan<Position>)> {
    let (tokens, diagnostics) = lexer::lex(source);
    assert_eq!(diagnostics, vec![], "{source}");
    tokens
}

/// Lexes and parses a whole source string.
///
/// # Arguments
/// - `parser`: the parser to run.
/// - `source`: the source, all of which must be parsed.
///
/// # Returns
/// What `parser` made, or `Err` with the parse errors.
pub fn parse<O>(
    parser: impl Parser<'static, Tokens, O, extra::Err<ParseError>>,
    source: &str,
) -> Result<O, Vec<ParseError>> {
    parse_tokens(parser, lex(source).into_iter())
}

/// Parses a whole list of tokens.
///
/// # Arguments
/// - `parser`: the parser to run.
/// - `tokens`: the tokens and their spans, all of which must be parsed. The parser clones the iterator to
///   backtrack, so for a long list use `iter().cloned()`: cloning an `into_iter()` copies every token left.
///
/// # Returns
/// What `parser` made, or `Err` with the parse errors.
pub fn parse_tokens<'src, I: TokenIter<'src>, O>(
    parser: impl Parser<
        'src,
        IterInput<I, SimpleSpan<Position>>,
        O,
        extra::Err<Rich<'src, Token, SimpleSpan<Position>>>,
    >,
    tokens: I,
) -> Result<O, Vec<Rich<'src, Token, SimpleSpan<Position>>>> {
    parser
        .parse(IterInput::new(tokens, ZERO_SPAN))
        .into_result()
}

/// Asserts that a source string gives a single parse error.
///
/// # Arguments
/// - `parser`: the parser to run.
/// - `source`: the source with the error.
/// - `found`: the token that the error is at.
/// - `expected`: a pattern that must be among the ones the error expected.
///
/// # Panics
/// If `source` parses, or gives any other errors.
///
/// # Examples
/// ```ignore
/// assert_error(ParsedType::parser(), "*;", at(Token::Semicolon, 2, 2), label("type"));
/// ```
pub fn assert_error<O: std::fmt::Debug>(
    parser: impl Parser<'static, Tokens, O, extra::Err<ParseError>>,
    source: &str,
    found: SimpleSpanned<Token, Position>,
    expected: RichPattern<'static, Token>,
) {
    let errors = parse(parser, source).expect_err(source);
    assert_eq!(errors.len(), 1, "{source}: {errors:?}");

    let error = &errors[0];
    assert_eq!(error.found(), Some(&found.inner), "{source}");
    assert_eq!(*error.span(), found.span, "{source}");
    assert!(
        error
            .expected()
            .any(|pattern| *pattern == expected),
        "{source}: {error:?}"
    );
}

/// Asserts that a parser recovers from every error in a source string.
///
/// # Arguments
/// - `parser`: the parser to run.
/// - `source`: the source with the errors, on one line.
/// - `marks`: a `^` under the start of the token that each error is at.
///
/// # Returns
/// What `parser` made.
///
/// # Panics
/// If the errors are not where the marks are, or the parser doesn't recover.
///
/// # Examples
/// ```ignore
/// assert_recovers(
///     Statement::parser(),
///     "{ let = 5; a b; };", //
///     "      ^      ^    ",
/// );
/// ```
pub fn assert_recovers<O>(
    parser: impl Parser<'static, Tokens, O, extra::Err<ParseError>>,
    source: &str,
    marks: &str,
) -> O {
    let tokens = IterInput::new(lex(source).into_iter(), ZERO_SPAN);
    let (output, errors) = parser
        .parse(tokens)
        .into_output_errors();

    let mut found: Vec<_> = errors
        .iter()
        .map(|error| error.span().start.char)
        .collect();
    found.sort();
    let expected: Vec<_> = marks
        .match_indices('^')
        .map(|(column, _)| column)
        .collect();
    assert_eq!(found, expected, "{source}: {errors:?}");

    output.expect(source)
}

/// Makes the expected pattern for a labelled parser.
///
/// # Arguments
/// - `name`: the parser's label.
pub fn label(name: &'static str) -> RichPattern<'static, Token> {
    RichPattern::Label(name.into())
}

/// Makes the expected pattern for a single token.
///
/// # Arguments
/// - `token`: the token.
pub fn token(token: Token) -> RichPattern<'static, Token> {
    RichPattern::Token(token.into())
}

/// Stub for the expression parser: accepts only a variable.
pub fn expr<'src, I: TokenIter<'src>>() -> parser!(Expr) {
    VarExpr::parser()
        .spanned()
        .map(PrimaryExpr::Var)
        .spanned()
        .map(Expr::Primary)
}

/// Stub for the statement parser: accepts only an empty statement.
pub fn statement<'src, I: TokenIter<'src>>() -> parser!(Statement) {
    just(Token::Semicolon).to(Statement::Empty)
}

/// Makes the node for a variable on line 1.
///
/// # Arguments
/// - `name`: the variable's name.
/// - `start`: the column the name starts at.
pub fn var(name: &str, start: usize) -> SimpleSpanned<Expr, Position> {
    let end = start + name.len() - 1;
    let var = VarExpr { name: at(name.to_string(), start, end) };
    at(
        Expr::Primary(at(PrimaryExpr::Var(at(var, start, end)), start, end)),
        start,
        end,
    )
}

/// Makes the node for a variable on line 1, for the nodes that box their expressions.
///
/// # Arguments
/// - `name`: the variable's name.
/// - `start`: the column the name starts at.
pub fn boxed_var(name: &str, start: usize) -> SimpleSpanned<Box<Expr>, Position> {
    let var = var(name, start);
    Spanned { inner: Box::new(var.inner), span: var.span }
}

/// Makes the node for a type without prefixes, on line 1.
///
/// # Arguments
/// - `basic`: the base type.
/// - `start`: the column of its first character.
/// - `end`: the column of its last character.
pub fn ty(basic: BasicType, start: usize, end: usize) -> SimpleSpanned<ParsedType, Position> {
    at(ParsedType::Basic(basic), start, end)
}

/// Makes the node for a `{}` on line 1.
///
/// # Arguments
/// - `start`: the column of the `{`.
pub fn empty_block(start: usize) -> SimpleSpanned<BlockExpr, Position> {
    at(BlockExpr { statements: vec![] }, start, start + 1)
}

/// Generates a random identifier.
///
/// # Arguments
/// - `rng`: the source of randomness.
pub fn rand_identifier(rng: &mut StdRng) -> String {
    let chars: Vec<char> = ('a'..='z')
        .chain('A'..='Z')
        .chain(['_'])
        .collect();
    Choose::new(&chars)
        .unwrap()
        .sample_string(rng, IDENTIFIER_LENGTH)
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
