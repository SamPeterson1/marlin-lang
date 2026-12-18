// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Uses of variables.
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

use std::fmt::Display;

use chumsky::prelude::*;
use chumsky::span::SimpleSpanned;

use crate::ast::TokenIter;
use crate::compiler::type_checker::ResolvedType;
use crate::lexer::Position;
use crate::lexer::Token;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VarId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub struct VarExpr {
    pub name: SimpleSpanned<String, Position>,
    pub id: Option<VarId>,
    pub ty: Option<ResolvedType>,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl Display for VarId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "var_{}", self.0)
    }
}

impl VarExpr {
    pub fn parser<'src, I: TokenIter<'src>>() -> parser!(Self) {
        select! { Token::Identifier(name) => name }
            .spanned()
            .map(|name: SimpleSpanned<String, Position>| Self { name, id: None, ty: None })
            .labelled("variable")
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
