// =============================================================================
// Copyright (C) 2026 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Everything after parsing: name resolution, type checking and code generation.
// =============================================================================

// -----------------------------------------------------------------------------
// Macros
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Modules
// -----------------------------------------------------------------------------

pub mod compiler;
mod mir;
pub mod mir_compiler;
pub mod resolver;
pub mod type_checker;
mod vx_asm;
pub mod vx_compiler;

// -----------------------------------------------------------------------------
// Imports
// -----------------------------------------------------------------------------

use crate::compiler::mir::MirContext;
use crate::compiler::resolver::TypeArena;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

/// What each stage of the compiler shares: where its types and its MIR are stored.
#[derive(Clone, Copy)]
pub struct CompilerContext<'ctx> {
    pub type_arena: &'ctx TypeArena,
    pub mir_context: &'ctx MirContext,
}

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

impl CompilerContext<'static> {
    /// Makes a context with nothing in it yet, whose memory is never freed.
    ///
    /// # Examples
    /// ```ignore
    /// let ctx = CompilerContext::leak();
    /// Resolver::resolve(&mut program, ctx);
    /// ```
    pub fn leak() -> Self {
        Self {
            type_arena: Box::leak(Box::new(TypeArena::new())),
            mir_context: Box::leak(Box::new(MirContext::new())),
        }
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
