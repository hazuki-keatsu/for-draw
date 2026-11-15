mod diagnostics;
mod file_access;
mod interpreter;
mod parser;
mod scanner;
mod sema;
mod source;

use clap::Parser;
use std::path::PathBuf;

use crate::file_access::write_file;

#[derive(Parser)]
#[command(name = "For-Draw")]
#[command(version, about = "The compiler for For-Draw language")]
struct Args {
    /// The path of source file
    source: PathBuf,
    /// The path of output svg file
    output: PathBuf,
}

fn main() {
    let args = Args::parse();
    let source = match file_access::read_file(&args.source) {
        Ok(src) => src,
        Err(e) => {
            eprintln!(
                "[Internal] <Driver> Fail to read {}: {}",
                args.source.display(),
                e
            );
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

    let checked_program = sema::analyze(program, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(3);
    }

    diagnostics.clear();

    let output = interpreter::run(checked_program, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(4);
    }

    diagnostics.clear();

    match write_file(&args.output, output) {
        Ok(()) => println!("Success to compile!"),
        Err(e) => {
            println!("[Internal] <Driver> Fail to write in output file: {e}");
            std::process::exit(5)
        }
    }
}
