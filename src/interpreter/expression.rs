use crate::{
    parser::ast::{BinaryOp, Expression, ExpressionKind, Function, UnaryOp},
    source::Offset,
};

pub enum RuntimeIssueKind {
    DivisionByZero,
    NonFiniteResult,
    FunctionDomain,
    PowerDomain,
    LoopStepLimitExceeded,
    InvalidCanvasSize,
    NonFiniteCoordinate,
    InvalidConfigValue,
    ForDrawButZeroTime,
}

pub struct RuntimeIssue {
    pub kind: RuntimeIssueKind,
    pub start: Offset,
    pub end: Offset,
}

pub fn runtime_issue_message(kind: &RuntimeIssueKind) -> String {
    match kind {
        RuntimeIssueKind::DivisionByZero => "Division by zero at runtime".into(),
        RuntimeIssueKind::NonFiniteResult => {
            "Runtime expression produced a non-finite result".into()
        }
        RuntimeIssueKind::FunctionDomain => "Function argument is outside its domain".into(),
        RuntimeIssueKind::PowerDomain => {
            "Power expression is outside the real-number domain".into()
        }
        RuntimeIssueKind::LoopStepLimitExceeded => "FOR loop step limit exceeded".into(),
        RuntimeIssueKind::InvalidCanvasSize => "The final canvas width and height must be positive".into(),
        RuntimeIssueKind::NonFiniteCoordinate => {
            "Coordinate transformation produced a non-finite value".into()
        }
        RuntimeIssueKind::InvalidConfigValue => {
            "Invalid configuration value; using the default".into()
        }
        RuntimeIssueKind::ForDrawButZeroTime => "FOR loop but zero time".into(),
    }
}

pub(super) fn execute_expression(t: f64, exp: &Expression) -> Result<f64, RuntimeIssue> {
    let start = Offset(exp.start.0);
    let end = Offset(exp.end.0);

    match &exp.kind {
        ExpressionKind::Number(value) => {
            if value.is_finite() {
                Ok(*value)
            } else {
                Err(RuntimeIssue {
                    kind: RuntimeIssueKind::NonFiniteResult,
                    start,
                    end,
                })
            }
        }
        ExpressionKind::Pi => Ok(std::f64::consts::PI),
        ExpressionKind::E => Ok(std::f64::consts::E),
        ExpressionKind::T => {
            if t.is_finite() {
                Ok(t)
            } else {
                Err(RuntimeIssue {
                    kind: RuntimeIssueKind::NonFiniteResult,
                    start,
                    end,
                })
            }
        }

        ExpressionKind::Unary { op, operand } => {
            let operand = execute_expression(t, operand)?;

            let result = match op {
                UnaryOp::Minus => -operand,
            };

            if result.is_finite() {
                Ok(result)
            } else {
                Err(RuntimeIssue {
                    kind: RuntimeIssueKind::NonFiniteResult,
                    start,
                    end,
                })
            }
        }

        ExpressionKind::Binary { left, op, right } => {
            let right_start = Offset(right.start.0);
            let right_end = Offset(right.end.0);
            let left = execute_expression(t, left)?;
            let right = execute_expression(t, right)?;

            if matches!(op, BinaryOp::Divide) && right == 0.0 {
                return Err(RuntimeIssue {
                    kind: RuntimeIssueKind::DivisionByZero,
                    start: right_start,
                    end: right_end,
                });
            }

            let result = match op {
                BinaryOp::Plus => left + right,
                BinaryOp::Minus => left - right,
                BinaryOp::Multiply => left * right,
                BinaryOp::Divide => left / right,
                BinaryOp::Power => left.powf(right),
            };

            if result.is_nan() && matches!(op, BinaryOp::Power) {
                Err(RuntimeIssue {
                    kind: RuntimeIssueKind::PowerDomain,
                    start,
                    end,
                })
            } else if !result.is_finite() {
                Err(RuntimeIssue {
                    kind: RuntimeIssueKind::NonFiniteResult,
                    start,
                    end,
                })
            } else {
                Ok(result)
            }
        }

        ExpressionKind::Call { function, argument } => {
            let argument_start = Offset(argument.start.0);
            let argument_end = Offset(argument.end.0);
            let argument = execute_expression(t, argument)?;

            if (matches!(function, Function::Sqrt) && argument < 0.0)
                || (matches!(function, Function::Ln) && argument <= 0.0)
            {
                return Err(RuntimeIssue {
                    kind: RuntimeIssueKind::FunctionDomain,
                    start: argument_start,
                    end: argument_end,
                });
            }

            let result = match function {
                Function::Sin => argument.sin(),
                Function::Cos => argument.cos(),
                Function::Tan => argument.tan(),
                Function::Sqrt => argument.sqrt(),
                Function::Exp => argument.exp(),
                Function::Ln => argument.ln(),
            };

            if result.is_finite() {
                Ok(result)
            } else {
                Err(RuntimeIssue {
                    kind: RuntimeIssueKind::NonFiniteResult,
                    start,
                    end,
                })
            }
        }
    }
}
