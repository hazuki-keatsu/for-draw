mod diagnostics;
mod file_loader;
mod interpreter;
mod ir;
mod parser;
mod scanner;
mod sema;
mod source;

use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "The compiler for a function drawing language")]
struct Args {
    /// The path of source file
    source: PathBuf,
}

fn main() {
    let args = Args::parse();
    let source = match file_loader::read_file(&args.source) {
        Ok(src) => src,
        Err(e) => {
            eprintln!("[Internal] Fail to read {}: {}", args.source.display(), e);
            std::process::exit(1);
        }
    };
    let mut diagnostics = diagnostics::DiagnosticBag::new();
    let tokens = scanner::scan(&source, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(1);
    }

    diagnostics.clear();

    let program = parser::parser(&tokens, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(2);
    }

    diagnostics.clear();

    let _analyzed_program = sema::analyze(program, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(3);
    }

    diagnostics.clear();
}
