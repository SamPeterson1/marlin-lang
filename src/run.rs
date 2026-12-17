use chumsky::{IterParser, Parser, input::IterInput, span::SimpleSpan};
use inkwell::context::Context;

use crate::{compiler::{compiler::Compiler, mir_compiler::MirCompiler, resolver::{self, Resolver}, type_checker::TypeChecker}, lexer::{self, Position}};
use std::process::Command;

pub fn run_files(files: String) {
    //read file to string
    let source = std::fs::read_to_string(files).expect("Unable to read file");

    let mut tokens = lexer::lex(&source);
    let mut program = crate::ast::Program::parser().parse(IterInput::new(tokens.iter().cloned(),SimpleSpan { start: Position::new(0, 0), end: Position::new(0, 0), context: () })).unwrap();
    Resolver::resolve(&mut program);
    TypeChecker::check(&mut program);
    let mir_context = Compiler::new().compile(&mut program);
    let context = Context::create();
    MirCompiler::compile(&context, &mir_context);

    Command::new("llc")
        .args(&["-relocation-model=pic", "build/output.ll", "-o", "build/output.s"])
        .status()
        .expect("Failed to convert LLVM IR to assembly");
    Command::new("gcc")
        .args(&["build/output.s", "-o", "build/output"])
        .status()
        .expect("Failed to compile output file");
}
