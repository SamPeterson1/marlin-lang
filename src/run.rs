// =============================================================================
// Copyright (C) 2026 Sam Peterson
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

use std::process::Command;

use chumsky::Parser;
use chumsky::input::IterInput;
use chumsky::span::SimpleSpan;
use inkwell::context::Context;

use crate::compiler::CompilerContext;
use crate::compiler::compiler::Compiler;
use crate::compiler::mir_compiler::MirCompiler;
use crate::compiler::resolver::Resolver;
use crate::compiler::type_checker::TypeChecker;
use crate::compiler::vx_compiler::VxCompiler;
use crate::lexer;
use crate::lexer::Position;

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
    let source = std::fs::read_to_string(files).expect("Unable to read file");

    let tokens = lexer::lex(&source);
    let mut program = crate::ast::Program::parser()
        .parse(IterInput::new(
            tokens.iter().cloned(),
            SimpleSpan {
                start: Position { line: 0, char: 0 },
                end: Position { line: 0, char: 0 },
                context: (),
            },
        ))
        .unwrap();
    let ctx = CompilerContext::leak();
    Resolver::resolve(&mut program, ctx);
    TypeChecker::check(&mut program, ctx);
    Compiler::compile(&mut program, ctx);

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

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------
