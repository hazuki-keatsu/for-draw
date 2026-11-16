mod diagnostics;
mod file_access;
mod interpreter;
mod parser;
mod scanner;
mod sema;
mod source;

use clap::Parser;
use colored::Colorize;
use std::path::PathBuf;

use crate::file_access::write_file;

#[derive(Clone, Copy)]
enum DebugStage {
    Tokens,
    Ast,
    Ir,
}

#[derive(Parser)]
#[command(name = "For-Draw")]
#[command(version, about = "The compiler for For-Draw language")]
struct Args {
    /// Dump the scanner's token stream and stop
    #[arg(long, conflicts_with_all = ["ast", "ir"])]
    tokens: bool,
    /// Dump the parsed AST and stop
    #[arg(long, conflicts_with_all = ["tokens", "ir"])]
    ast: bool,
    /// Dump the semantically checked IR and stop
    #[arg(long, conflicts_with_all = ["tokens", "ast"])]
    ir: bool,
    /// The path of source file
    source: PathBuf,
    /// The output path. Defaults to <source>.<ext> for the selected mode.
    output: Option<PathBuf>,
}

impl Args {
    fn debug_stage(&self) -> Option<DebugStage> {
        self.tokens
            .then_some(DebugStage::Tokens)
            .or_else(|| self.ast.then_some(DebugStage::Ast))
            .or_else(|| self.ir.then_some(DebugStage::Ir))
    }
}

fn main() {
    let args = Args::parse();
    let source = match file_access::read_file(&args.source) {
        Ok(src) => src,
        Err(e) => {
            eprintln!(
                "{}",
                format!(
                    "[Internal] <Driver> Fail to read {}: {}",
                    args.source.display(),
                    e
                )
                .magenta()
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
        std::process::exit(2);
    }

    if matches!(args.debug_stage(), Some(DebugStage::Tokens)) {
        let output = match &args.output {
            Some(path) => path,
            None => &args.source.with_extension("tokens"),
        };
        match write_file(output, format!("{:#?}", tokens)) {
            Ok(()) => println!("Success to output tokens!"),
            Err(e) => {
                eprintln!(
                    "{}",
                    format!("[Internal] <Driver> Fail to write in output file: {e}").magenta()
                );
                std::process::exit(6)
            }
        }
        return;
    }

    diagnostics.clear();

    let program = parser::parser(&tokens, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(3);
    }

    if matches!(args.debug_stage(), Some(DebugStage::Ast)) {
        let output = match &args.output {
            Some(path) => path,
            None => &args.source.with_extension("ast"),
        };
        match write_file(output, format!("{:#?}", program)) {
            Ok(()) => println!("Success to output ast!"),
            Err(e) => {
                eprintln!(
                    "{}",
                    format!("[Internal] <Driver> Fail to write in output file: {e}").magenta()
                );
                std::process::exit(6)
            }
        }
        return;
    }

    diagnostics.clear();

    let checked_program = sema::analyze(program, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(4);
    }

    if matches!(args.debug_stage(), Some(DebugStage::Ir)) {
        let output = match &args.output {
            Some(path) => path,
            None => &args.source.with_extension("ir"),
        };
        match write_file(output, format!("{:#?}", checked_program)) {
            Ok(()) => println!("Success to output ir!"),
            Err(e) => {
                eprintln!(
                    "{}",
                    format!("[Internal] <Driver> Fail to write in output file: {e}").magenta()
                );
                std::process::exit(6)
            }
        }
        return;
    }

    diagnostics.clear();

    let output = interpreter::run(checked_program, &mut diagnostics);

    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic.display(&source));
    }
    if diagnostics.has_error() {
        std::process::exit(5);
    }

    diagnostics.clear();

    let output_file = match args.output {
        Some(path) => path,
        None => args.source.with_extension("svg"),
    };

    match write_file(&output_file, output) {
        Ok(()) => println!("Success to compile!"),
        Err(e) => {
            eprintln!(
                "{}",
                format!("[Internal] <Driver> Fail to write in output file: {e}").magenta()
            );
            std::process::exit(6)
        }
    }
}
