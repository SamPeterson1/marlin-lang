use std::env;
use std::process;

mod ast;
//mod codegen;
mod compiler;
//mod diagnostic;
mod lexer;
//mod logger;
//mod parser;
//mod resolver;
mod run;
//mod type_checker;

fn main() {
    let mut args: Vec<String> = env::args().collect();
    args.remove(0);
    
    let vx = args.iter().any(|arg| arg == "--vx");
    args.retain(|arg| arg != "--vx");

    let len = args.len();

    if len != 1 {
        println!("Usage: marlinc [--vx] [script]");
        process::exit(1);
    } else {
        run::run_files(args[0].clone(), vx);
    }
}
