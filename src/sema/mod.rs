use crate::{diagnostics::DiagnosticBag, parser::ast::Program, sema::ir::CheckedProgram};

mod analyzer;
pub mod ir;

pub fn analyze(program: Program, diagnostics: &mut DiagnosticBag) -> CheckedProgram {
    analyzer::analyze_program(program, diagnostics)
}
