use crate::{diagnostics::DiagnosticBag, parser::ast::Program};

mod analyzer;

pub fn analyze(program: Program, diagnostics: &mut DiagnosticBag) -> Program {
    analyzer::analyze_program(program, diagnostics)
}
