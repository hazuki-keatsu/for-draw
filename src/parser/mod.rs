use crate::{diagnostics::DiagnosticBag, scanner::token::SpannedToken, parser::parser_impl::Parser};

pub mod ast;
mod parser_impl;

pub fn parser(tokens: &[SpannedToken], diagnostics: &mut DiagnosticBag) -> ast::Program {
    let mut parser = Parser::new(tokens, diagnostics);
    parser.parse_program()
}
