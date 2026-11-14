use crate::source::{Offset, Source};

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
    // Internal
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
    pub fn new() -> Self {
        Self {
            diagnostics: vec![],
        }
    }

    pub fn add(&mut self, offset: Offset, module: Module, level: DiagnosticLevel, message: String) {
        self.diagnostics.push(Diagnostic {
            offset,
            module,
            level,
            message,
        });
    }

    pub fn has_error(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| matches!(&diagnostic.level, DiagnosticLevel::Error))
    }

    pub fn clear(&mut self) {
        self.diagnostics.clear();
    }
}

impl Diagnostic {
    pub fn display(&self, source: &Source) -> String {
        let pos = source.line_col(&self.offset);
        format!(
            "[{:?}] <{:?}> {}:{}:{} {}",
            self.level, self.module, source.file_name, pos.0, pos.1, self.message
        )
    }
}
