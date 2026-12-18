// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Function calls.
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

use crate::ast::Expr;
use crate::ast::TokenIter;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct CallExpr {
    pub fn_name: SimpleSpanned<String, Position>,
    pub args: Vec<Box<Expr>>,
    pub ty: Option<ResolvedType>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl CallExpr {
    pub fn parser<'src, I: TokenIter<'src>>(expr: parser!(Expr)) -> parser!(Self) {
        select! { Token::Identifier(fn_name) => fn_name }
            .spanned()
            .then(
                expr.map(Box::new)
                    .separated_by(just(Token::Comma))
                    .collect()
                    .delimited_by(just(Token::LeftParen), just(Token::RightParen)),
            )
            .map(|(fn_name, args)| CallExpr { fn_name, args, ty: None })
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
