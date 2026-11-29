#![feature(mapped_lock_guards)]

use dotenv::dotenv;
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
//mod run;
//mod type_checker;

use std::fs::File;
use tracing::{info, info_span};
use tracing_forest::{ForestLayer, Printer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Registry};

#[tracing::instrument]
fn fib(n: u32) -> u32 {
    info!("fib!");

    if n == 0 {
        0
    } else if n == 1 {
        1
    } else {
        fib(n - 1) + fib(n - 2)
    }
}

#[tokio::main]
async fn main() {
    //dotenv().unwrap();

    // Setup a basic terminal drain
    
    // 1. Create or open your log file destination
    let log_file = File::create("forest.log").expect("Failed to create log file");

    // 2. Build a custom Printer targeting the file instead of stdout
    let file_printer = Printer::new().writer(log_file);

    // 3. Construct ForestLayer manually with the custom printer
    let forest_layer = ForestLayer::from(file_printer);

    Registry::default()
        .with(forest_layer)
        .init();


    info!("{}", fib(10));

    /*
    let mut args: Vec<String> = env::args().collect();
    args.remove(0);
    
    let len = args.len();

    if len < 1 {
        println!("Usage: untitled [script]");
        process::exit(1);
    } else {
        run::run_files(args).await;
    }
    */
}