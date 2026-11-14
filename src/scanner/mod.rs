use crate::{diagnostics::DiagnosticBag, scanner::token::SpannedToken, source::Source};

pub mod token;
mod scanner_impl;
use scanner_impl::Scanner;

pub fn scan(source: &Source, diagnostics: &mut DiagnosticBag) -> Vec<SpannedToken> {
    let mut scanner = Scanner::new(source, diagnostics);
    let mut tokens = Vec::new();
    loop {
        let token = scanner.token();
        let eof = token.tok == token::Token::EOF;
        tokens.push(token);
        if eof {
            return tokens;
        }
    }
}
