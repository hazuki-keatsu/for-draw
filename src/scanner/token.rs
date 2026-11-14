use crate::source::Offset;

#[derive(PartialEq, Debug)]
pub enum Token {
    /// End of File
    EOF,
    /// Illegal Token
    Illegal,

    // For number used in source
    Number(f64),
    // Pre-define number
    Pi,
    E,

    // Keyword
    Origin,
    Scale,
    Rot,
    Is,
    For,
    From,
    To,
    Step,
    Draw,

    // T in for-draw
    T,

    // Pre-defined function
    Sin,
    Cos,
    Tan,
    Sqrt,
    Exp,
    Ln,

    // Operator
    /// +
    Plus,
    /// -
    Minus,
    /// *
    Multiple,
    /// /
    Division,
    /// **
    DoubleMultiple,
    /// (
    LeftParen,
    /// )
    RightParen,
    /// ,
    Comma,
    /// ;
    Semicolon,

    /// Config Extension
    Config,
    /// Config Key
    ConfigKey(ConfigKey),
    /// Config String
    ConfigString(String),
}

#[derive(PartialEq, Eq, Debug)]
pub enum ConfigKey {
    MaxStep,
    CanvasPadding,
    Fill,
    Stroke,
    Background,
    Accuracy,
}

pub struct SpannedToken {
    pub(super) tok: Token,
    pub(super) start: Offset,
    pub(super) end: Offset,
}
