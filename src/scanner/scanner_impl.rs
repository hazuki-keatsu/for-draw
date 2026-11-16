use super::token::{ConfigKey, SpannedToken, Token};
use crate::{
    diagnostics::{DiagnosticBag, DiagnosticLevel, Module},
    source::{Offset, Source},
};

pub(super) struct Scanner<'src, 'diagnostics> {
    source: &'src Source,
    diagnostics: &'diagnostics mut DiagnosticBag,
    current: Offset,
}

impl<'src, 'diagnostics> Scanner<'src, 'diagnostics> {
    pub fn new(source: &'src Source, diagnostics: &'diagnostics mut DiagnosticBag) -> Self {
        Self {
            source,
            diagnostics,
            current: Offset(0),
        }
    }

    fn skip_current_token(&mut self) {
        let bytes = &self.source.src;
        // Skip the current token
        while self.current.0 < bytes.len()
            && (bytes[self.current.0].is_ascii_alphanumeric() || bytes[self.current.0] == b'_')
        {
            self.current.0 += 1;
        }
        self.skip_comment();
    }

    fn skip_current_string(&mut self) {
        let bytes = &self.source.src;
        self.current.0 += 1;
        while self.current.0 < bytes.len()
            && bytes[self.current.0] != b'"'
            && bytes[self.current.0] != b'\n'
            && bytes[self.current.0] != b'\r'
        {
            self.current.0 += 1;
        }
        if self.current.0 < bytes.len() && bytes[self.current.0] == b'"' {
            self.current.0 += 1;
        }
        self.skip_comment();
    }

    fn skip_comment(&mut self) {
        let bytes = &self.source.src;
        loop {
            // Skip the whitespace in the front of line
            while self.current.0 < bytes.len() && bytes[self.current.0].is_ascii_whitespace() {
                self.current.0 += 1;
            }
            // Skip the comment body
            if self.current.0 + 1 < bytes.len()
                && ((bytes[self.current.0] == b'/' && bytes[self.current.0 + 1] == b'/')
                    || (bytes[self.current.0] == b'-' && bytes[self.current.0 + 1] == b'-'))
            {
                while self.current.0 < bytes.len() && bytes[self.current.0] != b'\n' {
                    self.current.0 += 1;
                }
            } else {
                break;
            }
        }
    }

    fn report_number_error(&mut self, start: usize, end: usize, message: String) {
        self.diagnostics.add(
            (Offset(start), Offset(end)),
            Module::Scanner,
            DiagnosticLevel::Error,
            message,
        );
        self.skip_current_token();
    }

    fn report_string_error(&mut self, start: usize, end: usize, message: String) {
        self.diagnostics.add(
            (Offset(start), Offset(end)),
            Module::Scanner,
            DiagnosticLevel::Error,
            message,
        );
        self.skip_current_string();
    }

    pub fn token(&mut self) -> SpannedToken {
        let bytes = &self.source.src;
        self.skip_comment();
        let mut i = self.current.0;
        let start = i;
        let tok = if i == bytes.len() {
            Token::EOF
        } else if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            i += 1;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let name = match std::str::from_utf8(&bytes[start..i]) {
                Ok(name) => name,
                Err(error) => {
                    // Dead brach
                    // Because is_ascii_alphabetic() makes non-UTF-8 can not reach here
                    self.report_number_error(
                        start,
                        i,
                        format!("Invalid UTF-8 in identifier: {error}"),
                    );
                    return SpannedToken {
                        tok: Token::Illegal,
                        start: Offset(start),
                        end: Offset(i),
                    };
                }
            };
            match name {
                "__MAX_STEP" => Token::ConfigKey(ConfigKey::MaxStep),
                "__CANVAS_PADDING" => Token::ConfigKey(ConfigKey::CanvasPadding),
                "__FILL" => Token::ConfigKey(ConfigKey::Fill),
                "__STROKE" => Token::ConfigKey(ConfigKey::Stroke),
                "__BACKGROUND" => Token::ConfigKey(ConfigKey::Background),
                "__ACCURACY" => Token::ConfigKey(ConfigKey::Accuracy),
                _ => match name.to_ascii_uppercase().as_str() {
                    "ORIGIN" => Token::Origin,
                    "SCALE" => Token::Scale,
                    "ROT" => Token::Rot,
                    "IS" => Token::Is,
                    "FOR" => Token::For,
                    "FROM" => Token::From,
                    "TO" => Token::To,
                    "STEP" => Token::Step,
                    "DRAW" => Token::Draw,
                    "PI" => Token::Pi,
                    "E" => Token::E,
                    "T" => Token::T,
                    "SIN" => Token::Sin,
                    "COS" => Token::Cos,
                    "TAN" => Token::Tan,
                    "SQRT" => Token::Sqrt,
                    "EXP" => Token::Exp,
                    "LN" => Token::Ln,
                    "CONFIG" => Token::Config,
                    _ => {
                        self.diagnostics.add(
                            (Offset(start), Offset(i)),
                            Module::Scanner,
                            DiagnosticLevel::Error,
                            format!("Unknown identifier: {name}"),
                        );
                        Token::Illegal
                    }
                },
            }
        } else if bytes[i].is_ascii_digit() {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'.' {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text = match std::str::from_utf8(&bytes[start..i]) {
                Ok(text) => text,
                Err(error) => {
                    // Dead brach
                    // Because is_ascii_digit() makes non-UTF-8 can not reach here
                    self.report_number_error(start, i, format!("Invalid UTF-8 in number: {error}"));
                    return SpannedToken {
                        tok: Token::Illegal,
                        start: Offset(start),
                        end: Offset(i),
                    };
                }
            };
            match text.parse() {
                Ok(number) => Token::Number(number),
                Err(error) => {
                    // Dead branch
                    // Overflow will not reach here.
                    // And the scanner only accept "Num.Num", "Num.", "Num". All the forms ahead can be parsed by String.parse().
                    self.report_number_error(start, i, format!("Invalid number: {error}"));
                    return SpannedToken {
                        tok: Token::Illegal,
                        start: Offset(start),
                        end: Offset(i),
                    };
                }
            }
        } else if bytes[i] == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' && bytes[i] != b'\n' && bytes[i] != b'\r' {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'"' {
                i += 1;
                match std::str::from_utf8(&bytes[start + 1..i - 1]) {
                    Ok(value) => Token::ConfigString(value.into()),
                    Err(error) => {
                        self.report_string_error(
                            start,
                            i,
                            format!("Invalid UTF-8 in string: {error}"),
                        );
                        return SpannedToken {
                            tok: Token::Illegal,
                            start: Offset(start),
                            end: Offset(i),
                        };
                    }
                }
            } else {
                self.report_string_error(start, i, "Unterminated string".into());
                return SpannedToken {
                    tok: Token::Illegal,
                    start: Offset(start),
                    end: Offset(i),
                };
            }
        } else {
            i += 1;
            match bytes[start] {
                b'+' => Token::Plus,
                b'-' => Token::Minus,
                b'*' if i < bytes.len() && bytes[i] == b'*' => {
                    i += 1;
                    Token::DoubleMultiple
                }
                b'*' => Token::Multiple,
                b'/' => Token::Division,
                b'(' => Token::LeftParen,
                b')' => Token::RightParen,
                b',' => Token::Comma,
                b';' => Token::Semicolon,
                byte => {
                    self.diagnostics.add(
                        (Offset(start), Offset(i)),
                        Module::Scanner,
                        DiagnosticLevel::Error,
                        format!("Illegal character: {}", byte_to_char(byte)),
                    );
                    Token::Illegal
                }
            }
        };
        self.current = Offset(i);
        SpannedToken {
            tok,
            start: Offset(start),
            end: Offset(i),
        }
    }
}

fn byte_to_char(b: u8) -> String {
    if b.is_ascii() {
        String::from(b as char)
    } else {
        String::from(format!("0x{b:02X}"))
    }
}
