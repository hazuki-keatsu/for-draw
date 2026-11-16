use crate::source::Offset;

#[derive(Debug)]
pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug)]
pub struct Statement {
    pub kind: StatementKind,
    pub start: Offset,
    pub end: Offset,
}

#[derive(Debug)]
pub enum StatementKind {
    Origin {
        x: Expression,
        y: Expression,
    },
    Scale {
        x: Expression,
        y: Expression,
    },
    Rot {
        angle: Expression,
    },
    For {
        from: Expression,
        to: Expression,
        step: Expression,
        x: Expression,
        y: Expression,
    },
    Config {
        key: ConfigKey,
        value: ConfigValue,
    },
}

#[derive(Debug)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub start: Offset,
    pub end: Offset,
}

#[derive(Debug)]
pub enum ExpressionKind {
    Number(f64),
    Pi,
    E,
    T,

    Unary {
        op: UnaryOp,
        operand: Box<Expression>,
    },

    Binary {
        left: Box<Expression>,
        op: BinaryOp,
        right: Box<Expression>,
    },

    Call {
        function: Function,
        argument: Box<Expression>,
    },
}

#[derive(Debug)]
pub enum ConfigKey {
    MaxStep,
    CanvasPadding,
    Fill,
    Stroke,
    Background,
    Accuracy,
}

#[derive(Debug)]
pub enum ConfigValue {
    Expression(Expression),
    String(String),
    Tuple2(Expression, Expression),
    Tuple4(Expression, Expression, Expression, Expression),
}

#[derive(Debug)]
pub enum UnaryOp {
    Minus,
}

#[derive(Debug)]
pub enum BinaryOp {
    Plus,
    Minus,
    Multiply,
    Divide,
    Power,
}

#[derive(Debug)]
pub enum Function {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Exp,
    Ln,
}
