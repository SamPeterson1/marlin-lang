use std::collections::HashSet;
use std::sync::Arc;
use std::env;
use std::io;
use std::path::Path;

use crate::ast::Scope;
use crate::compiler::Compiler;
use crate::compiler::global_resolver;
use crate::compiler::global_resolver::GlobalResolver;
use crate::compiler::local_resolver::LocalResolver;
use crate::compiler::visit::ASTVisitor;
use crate::diagnostic::Diagnostic;
use crate::logger::{CONSOLE_LOGGER, FileLogger, Log};
use crate::parser::ExprParser;
use crate::lexer::Lexer;

static LOG_SOURCE: &str = "Runner";

enum ParseError {
    IoError(io::Error),
    Diagnostics(Vec<Diagnostic>),
}

fn log_diagnostics(scope: &Scope, diagnostics: &[Diagnostic]) -> bool {
    for diagnostic in diagnostics {
        LOG_SOURCE.log_error(&CONSOLE_LOGGER, format!("In scope {}: {}", scope.path.to_string(), diagnostic));
    }

    !diagnostics.is_empty()
}

async fn compile_scope<'ast>(scope: &'ast Scope, compiler: &Compiler<'ast>) {
    let path = scope.path.segments.iter().map(|s| s.clone()).collect::<Vec<_>>();
    let log_target = FileLogger::new(&Path::new("modules").join(Path::new(&path.join("_"))).with_extension("log"));
    let symbol_table = compiler.symbol_tables.get(path.as_slice()).unwrap();
    
    let local_resolver: LocalResolver<'_, 'ast> = LocalResolver::new(&log_target, &compiler, symbol_table);

    let (local_resolved, unknown_variables) = local_resolver.resolve(scope);

    // Hack for now. Wait on sync barrier to ensure all local resolvers are done before starting global resolution
    compiler.local_resolver_sync.wait().await;

    let global_resolver = GlobalResolver::new(unknown_variables, &log_target, &compiler, symbol_table);
    let (_global_resolved, _diagnostics) = global_resolver.resolve(&local_resolved);
}

async fn read_file(file: impl AsRef<Path>) -> io::Result<String> {
    let working_dir = env::current_dir()?;
    let path = working_dir.join(Path::new(file.as_ref()));

    Ok(tokio::fs::read_to_string(path).await?)
}

async fn parse_file(file_path: impl AsRef<Path>) -> Result<Scope, ParseError> {
    let contents = match read_file(&file_path).await {
        Ok(c) => c,
        Err(e) => {
            LOG_SOURCE.log_error(&CONSOLE_LOGGER, format!("Error reading file {}: {}", file_path.as_ref().display(), e));
            return Err(ParseError::IoError(e));
        }
    };

    let file_logger = FileLogger::new(&Path::new("parser").join(&file_path).with_extension("log"));

    let mut diagnostics = Vec::new();
    let lexer = Lexer::new(&file_logger, &contents, &mut diagnostics);
    let tokens = lexer.parse();

    if !diagnostics.is_empty() {
        return Err(ParseError::Diagnostics(diagnostics));
    }

    let parser = ExprParser::new(&file_logger, tokens, &mut diagnostics);
    let scopes = parser.parse();

    if !diagnostics.is_empty() {
        return Err(ParseError::Diagnostics(diagnostics));
    }

    Ok(scopes.unwrap())
}  

pub async fn get_scopes(files: &[String]) -> Option<Vec<Scope>> {
    let mut thread_handles = Vec::new();

    for file in files {
        let future = parse_file(file.to_string());
        let thread_handle = tokio::spawn(future);
        thread_handles.push((file, thread_handle));
    }

    let mut scopes = Vec::new();
    let mut success = true;

    for (file, thread_handle) in thread_handles {
        match thread_handle.await.unwrap() {
            Ok(scope) => {
                scopes.push(scope);
            },
            Err(parse_error) => {
                success = false;

                match parse_error {
                    ParseError::Diagnostics(diagnostics) => {
                        for diagnostic in diagnostics {
                            LOG_SOURCE.log_error(&CONSOLE_LOGGER, format!("In file {}: {}", file, diagnostic));
                        }
                    },
                    ParseError::IoError(err) => {
                        LOG_SOURCE.log_error(&CONSOLE_LOGGER, format!("I/O error in file {}: {}", file, err));
                    }
                }
            }
        }
    }

    if !success {
        LOG_SOURCE.log_error(&CONSOLE_LOGGER, "Aborting due to previous errors.");
        return None;
    }

    let mut flattened_scopes = Vec::new();
    let mut path_set = HashSet::new();

    for scope in scopes.into_iter().map(|scope| scope.flatten()).flatten() {
        flattened_scopes.push(scope);
    }

    for scope in &flattened_scopes {
        if !path_set.insert(&*scope.path) {
            LOG_SOURCE.log_error(&CONSOLE_LOGGER, format!("Duplicate scope path detected: {}", scope.path.to_string()));
        }
    }

    Some(flattened_scopes)
}

pub async fn run_files(files: Vec<String>) {
    // Leak the AST because we need it for the whole program lifetime
    let flattened_scopes = match get_scopes(&files).await {
        Some(scopes) => scopes,
        None => return,
    }.leak();
    
    // Convert to & from &mut to allow Copy into async closure
    // Leak the compiler because we need it for the whole program lifetime
    let compiler = Box::leak(Box::new(Compiler::new(flattened_scopes.iter()))) as &Compiler;

    let mut thread_handles = Vec::new();

    for scope in flattened_scopes.iter() {
        let future = compile_scope(scope, compiler);
        let thread_handle = tokio::spawn(future);
        
        thread_handles.push(thread_handle);
    }

    for handle in thread_handles {
        let _ = handle.await;
    }
}