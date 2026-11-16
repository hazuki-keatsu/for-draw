use crate::{
    parser::ast::{ConfigKey, Expression},
    source::Offset,
};

#[derive(Debug)]
pub struct CheckedProgram {
    pub statements: Vec<CheckedStatement>,
}

#[derive(Debug)]
pub struct CheckedStatement {
    pub kind: CheckedStatementKind,
    pub start: Offset,
    pub end: Offset,
}

#[derive(Debug)]
pub enum CheckedStatementKind {
    Origin {
        x: f64,
        y: f64,
    },
    Scale {
        x: f64,
        y: f64,
    },
    Rot {
        angle: f64,
    },
    For {
        from: f64,
        to: f64,
        step: f64,
        x: Expression,
        y: Expression,
    },
    Config {
        key: ConfigKey,
        value: CheckedConfigValue,
    },
}
#[derive(Debug)]
pub struct CheckedNumber {
    pub value: f64,
    pub start: Offset,
    pub end: Offset,
}

#[derive(Debug)]
pub enum CheckedConfigValue {
    Constant(CheckedNumber),
    String(String),
    Tuple2(CheckedNumber, CheckedNumber),
    Tuple4(CheckedNumber, CheckedNumber, CheckedNumber, CheckedNumber),
}
