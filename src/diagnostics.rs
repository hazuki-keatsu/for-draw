use crate::source::{Offset, Source};
use std::{cell::RefCell, rc::Rc};

thread_local! {
    static BAG: Rc<RefCell<DiagnosticBag>> = Rc::new(RefCell::new(DiagnosticBag::new()));
}

pub struct DiagnosticBag {
    diagnostics: Vec<Diagnostic>,
}

pub struct Diagnostic {
    offset: Offset,
    module: Module,
    level: DiagnosticLevel,
    message: String,
}

#[derive(Debug)]
pub enum Module {
    FileLoader,
    Scanner,
    Parser,
    Semantic,
    IR,
    Interpreter,
}

#[derive(Debug)]
pub enum DiagnosticLevel {
    Error,
    Warning,
}

impl IntoIterator for DiagnosticBag {
    type Item = Diagnostic;
    type IntoIter = std::vec::IntoIter<Diagnostic>;

    fn into_iter(self) -> Self::IntoIter {
        self.diagnostics.into_iter()
    }
}

impl<'a> IntoIterator for &'a DiagnosticBag {
    type Item = &'a Diagnostic;
    type IntoIter = std::slice::Iter<'a, Diagnostic>;

    fn into_iter(self) -> Self::IntoIter {
        self.diagnostics.iter()
    }
}

impl DiagnosticBag {
    fn new() -> Self {
        Self {
            diagnostics: vec![],
        }
    }

    pub fn get() -> Rc<RefCell<DiagnosticBag>> {
        BAG.with(Rc::clone)
    }

    pub fn add(&mut self, offset: Offset, module: Module, level: DiagnosticLevel, message: String) {
        self.diagnostics.push(Diagnostic {
            offset,
            module,
            level,
            message,
        });
    }
}

impl Diagnostic {
    pub fn display(&self, source: &Source) -> String {
        let pos = source.line_col(&self.offset);
        format!(
            "{}:{}:{} [{:?}] <{:?}> {}",
            source.file_name, pos.0, pos.1, self.level, self.module, self.message
        )
    }
}
