// =============================================================================
// Copyright (C) 2027 Sam Peterson
// Licensed under the GNU General Public License v3.0; see LICENSE.
//
// Description:
// Runs the whole pipeline, from a source file to an executable.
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

use std::process;
use std::process::Command;

use inkwell::context::Context;
use marlin_frontend::ast::Program;
use marlin_frontend::compiler::CompilerContext;
use marlin_frontend::compiler::compiler::Compiler;
use marlin_frontend::diagnostic::Diagnostic;
use marlin_frontend::hir::HirResolver;

use crate::mir_compiler::MirCompiler;
use crate::vx_compiler::VxCompiler;

// -----------------------------------------------------------------------------
// Types
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Traits
// -----------------------------------------------------------------------------

// -----------------------------------------------------------------------------
// Impls
// -----------------------------------------------------------------------------

pub fn run_files(files: String, vx: bool) {
    //read file to string
    let source = std::fs::read_to_string(&files).expect("Unable to read file");

    let (program, diagnostics) = Program::parse(&source);
    if !diagnostics.is_empty() {
        exit_with(&files, diagnostics);
    }
    let ctx = CompilerContext::leak();
    let hir = HirResolver::resolve(program, ctx)
        .unwrap_or_else(|diagnostics| exit_with(&files, diagnostics));
    Compiler::compile(&hir, ctx);

    if vx {
        VxCompiler::compile(ctx.mir_context);
        return;
    }

    let context = Context::create();
    MirCompiler::compile(&context, ctx.mir_context);

    Command::new("llc")
        .args(&[
            "-relocation-model=pic",
            "build/output.ll",
            "-o",
            "build/output.s",
        ])
        .status()
        .expect("Failed to convert LLVM IR to assembly");
    Command::new("gcc")
        // `%` on floats calls fmod or fmodf, which are in libm
        .args(&["build/output.s", "-o", "build/output", "-lm"])
        .status()
        .expect("Failed to compile output file");
}

/// Prints errors in the order that they are in the source, and exits with status 1.
///
/// # Arguments
/// - `file`: the path of the source file.
/// - `diagnostics`: the errors.
fn exit_with(file: &str, mut diagnostics: Vec<Diagnostic>) -> ! {
    diagnostics.sort_by_key(|diagnostic| diagnostic.span.start);
    for diagnostic in diagnostics {
        eprintln!("{file}:{diagnostic}");
    }
    process::exit(1);
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
