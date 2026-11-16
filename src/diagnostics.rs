use crate::source::{Offset, Source};
use colored::Colorize;

pub struct DiagnosticBag {
    diagnostics: Vec<Diagnostic>,
}

pub struct Diagnostic {
    span: (Offset, Offset),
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
    Interpreter,
    // Driver
}

#[derive(Debug, PartialEq, Eq)]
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

    pub fn add(
        &mut self,
        span: (Offset, Offset),
        module: Module,
        level: DiagnosticLevel,
        message: String,
    ) {
        self.diagnostics.push(Diagnostic {
            span,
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
        const TAB_WIDTH: usize = 4;

        let (start_offset, end_offset) = (&self.span.0, &self.span.1);
        let start = source.line_col(start_offset);
        let end = source.line_col(end_offset);
        let mut output = match self.level {
            DiagnosticLevel::Error => format!(
                "[{:?}] <{:?}> {}\n",
                self.level, self.module, source.file_name,
            )
            .red()
            .to_string(),
            DiagnosticLevel::Warning => format!(
                "[{:?}] <{:?}> {}\n",
                self.level, self.module, source.file_name,
            )
            .yellow()
            .to_string(),
        };

        for line_index in start.0..=end.0 {
            let line = source.get_line(line_index);
            let expanded_line = expand_tabs(&line, TAB_WIDTH);
            // Marker start pointer
            let line_start = if line_index == start.0 { start.1 } else { 0 };
            let line_end = if line_index == end.0 {
                end.1
            } else {
                line.chars().count()
            };
            let marker_start = visual_column(&line, line_start, TAB_WIDTH);
            let marker_end = visual_column(&line, line_end, TAB_WIDTH);
            // To avoid usize underflow
            let marker_length = marker_end.saturating_sub(marker_start).max(1);

            output.push_str(&format!("{:>4} | {}\n", line_index + 1, expanded_line));
            output.push_str(
                &format!(
                    "     {} {}{}{}\n\n",
                    "|",
                    " ".repeat(marker_start).blue(),
                    "^".repeat(marker_length).blue(),
                    if line_index == start.0 {
                        format!(" {}", self.message).blue().to_string()
                    } else {
                        String::new()
                    },
                )
            );
        }

        output
    }
}

fn visual_column(line: &str, char_column: usize, tab_width: usize) -> usize {
    let mut column = 0;

    for (index, character) in line.chars().enumerate() {
        if index >= char_column {
            break;
        }

        if character == '\t' {
            column += tab_width - (column % tab_width);
        } else {
            column += 1;
        }
    }

    column
}

/// Expand tab with space
fn expand_tabs(line: &str, tab_width: usize) -> String {
    let mut expanded = String::with_capacity(line.len());
    let mut column = 0;

    for character in line.chars() {
        if character == '\t' {
            let spaces = tab_width - (column % tab_width);
            expanded.extend(std::iter::repeat_n(' ', spaces));
            column += spaces;
        } else {
            expanded.push(character);
            column += 1;
        }
    }

    expanded
}
