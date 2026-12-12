use chumsky::{IterParser, Parser, input::IterInput, span::SimpleSpan};
use inkwell::context::Context;

use crate::{compiler::{compiler::Compiler, resolver::{self, Resolver}}, lexer::{self, Position}};
use std::process::Command;

pub fn run_files(files: String) {
    //read file to string
    let source = std::fs::read_to_string(files).expect("Unable to read file");

    let mut tokens = lexer::lex(&source);
    let mut program = crate::ast::ASTNode::parser().spanned().repeated().at_least(1).collect::<Vec<_>>().parse(IterInput::new(tokens.iter().cloned(),SimpleSpan { start: Position::new(0, 0), end: Position::new(0, 0), context: () })).unwrap();
    Resolver::resolve(&mut program);
    let context = Context::create();
    let mut compiler = Compiler::new(&context);
    compiler.compile(&program);

    Command::new("llc")
        .args(&["output.ll", "-o", "output.s"])
        .status()
        .expect("Failed to convert LLVM IR to assembly");
    Command::new("gcc")
        .args(&["output.s", "-o", "output"])
        .status()
        .expect("Failed to compile output file");
}
