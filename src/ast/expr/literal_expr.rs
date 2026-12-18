// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Literals.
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

use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::TokenIter;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int(u64),
    Double(f64),
    Bool(bool),
    Char(char),
    String(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiteralExpr {
    pub value: SimpleSpanned<Literal, Position>,
    /// Filled in by the type checker.
    pub ty: Option<ResolvedType>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl LiteralExpr {
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        select! {
            Token::IntLiteral(value) => Literal::Int(value),
            Token::DoubleLiteral(value) => Literal::Double(value.into()),
            Token::BoolLiteral(value) => Literal::Bool(value),
            Token::CharLiteral(value) => Literal::Char(value),
            Token::StringLiteral(value) => Literal::String(value),
        }
        .spanned()
        .map(|value| Self { value, ty: None })
        .labelled("literal")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
