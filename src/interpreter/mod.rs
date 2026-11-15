use crate::{diagnostics::DiagnosticBag, sema::ir::CheckedProgram};

mod color_string;
mod config;
mod expression;
mod interpreter_impl;
mod point;

pub type SVGString = String;

pub fn run(ir: CheckedProgram, diagnostics: &mut DiagnosticBag) -> SVGString {
    let mut interpreter = interpreter_impl::Interpreter::new(diagnostics);

    for stmt in ir.statements {
        interpreter.execute(stmt);
    }

    interpreter.finish()
}
