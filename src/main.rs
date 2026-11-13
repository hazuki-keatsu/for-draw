mod scanner;
mod parser;
mod ir;
mod interpreter;
mod file_loader;
mod diagnostics;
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
}
