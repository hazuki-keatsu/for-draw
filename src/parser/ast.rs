use crate::source::Offset;

pub struct Program {
    pub statements: Vec<Statement>,
}

pub struct Statement {
    pub kind: StatementKind,
    pub start: Offset,
    pub end: Offset,
}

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

pub struct Expression {
    pub kind: ExpressionKind,
    pub start: Offset,
    pub end: Offset,
}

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

pub enum ConfigKey {
    MaxStep,
    CanvasPadding,
    Fill,
    Stroke,
    Background,
    Accuracy,
}

pub enum ConfigValue {
    Expression(Expression),
    String(String),
    Tuple2(Expression, Expression),
    Tuple4(Expression, Expression, Expression, Expression),
}

pub enum UnaryOp {
    Minus,
}

pub enum BinaryOp {
    Plus,
    Minus,
    Multiply,
    Divide,
    Power,
}

pub enum Function {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Exp,
    Ln,
}
