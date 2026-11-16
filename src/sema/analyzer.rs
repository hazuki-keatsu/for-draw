use colored::Colorize;

use crate::{
    diagnostics::{DiagnosticBag, DiagnosticLevel, Module},
    parser::ast::{
        BinaryOp, ConfigValue, Expression, ExpressionKind, Function, Program, Statement,
        StatementKind, UnaryOp,
    },
    sema::ir::{
        CheckedConfigValue, CheckedNumber, CheckedProgram, CheckedStatement, CheckedStatementKind,
    },
    source::Offset,
};

pub enum EvaluationErrorKind {
    DivisionByZero,
    NonFiniteResult,
    FunctionDomain,
}

pub struct EvaluationError {
    pub kind: EvaluationErrorKind,
    pub start: Offset,
    pub end: Offset,
}

// All the Config is the runtime configuration,
// so Config will not be semantically analyzed here.
pub enum SemanticErrorKind {
    ConstantEvaluation(EvaluationErrorKind),
    ZeroLoopStep,
    TNotAllowedHere,
}

pub struct SemanticError {
    pub kind: SemanticErrorKind,
    pub start: Offset,
    pub end: Offset,
}

pub fn analyze_program(program: Program, diagnostics: &mut DiagnosticBag) -> CheckedProgram {
    let mut stmts = Vec::<CheckedStatement>::with_capacity(program.statements.len());

    for statement in program.statements {
        match analyze_statement(statement) {
            Ok(statement) => stmts.push(statement),

            Err(error) => {
                diagnostics.add(
                    (error.start, error.end),
                    Module::Semantic,
                    DiagnosticLevel::Error,
                    semantic_error_message(&error.kind),
                );
            }
        }
    }

    CheckedProgram { statements: stmts }
}

fn semantic_error_message(kind: &SemanticErrorKind) -> String {
    match kind {
        SemanticErrorKind::ConstantEvaluation(error) => match error {
            EvaluationErrorKind::DivisionByZero => "Division by zero in constant expression".into(),

            EvaluationErrorKind::NonFiniteResult => {
                "Constant expression produced a non-finite result".into()
            }

            EvaluationErrorKind::FunctionDomain => "Function argument is outside its domain".into(),
        },

        SemanticErrorKind::ZeroLoopStep => "FOR loop step must not be zero".into(),

        SemanticErrorKind::TNotAllowedHere => "T is only allowed in FOR DRAW coordinates".into(),
    }
}

pub fn analyze_statement(stmt: Statement) -> Result<CheckedStatement, SemanticError> {
    let start = stmt.start;
    let end = stmt.end;

    match stmt.kind {
        StatementKind::Origin { x, y } => {
            let x = analyze_expression(x, true)?.into_constant();
            let y = analyze_expression(y, true)?.into_constant();

            Ok(CheckedStatement {
                kind: CheckedStatementKind::Origin { x, y },
                start,
                end,
            })
        }
        StatementKind::Scale { x, y } => {
            let x = analyze_expression(x, true)?.into_constant();
            let y = analyze_expression(y, true)?.into_constant();

            Ok(CheckedStatement {
                kind: CheckedStatementKind::Scale { x, y },
                start,
                end,
            })
        }
        StatementKind::Rot { angle } => {
            let angle = analyze_expression(angle, true)?.into_constant();

            Ok(CheckedStatement {
                kind: CheckedStatementKind::Rot { angle },
                start,
                end,
            })
        }
        StatementKind::For {
            from,
            to,
            step,
            x,
            y,
        } => {
            let from = analyze_expression(from, true)?.into_constant();
            let to = analyze_expression(to, true)?.into_constant();
            let step = analyze_expression(step, true)?;

            match step.constant() {
                Some(n) => {
                    if n == 0.0 {
                        let (start, end) = step.span();
                        return Err(SemanticError {
                            kind: SemanticErrorKind::ZeroLoopStep,
                            start,
                            end,
                        });
                    }
                }
                None => unreachable!(),
            }

            let x = analyze_expression(x, false)?.into_expression();
            let y = analyze_expression(y, false)?.into_expression();

            Ok(CheckedStatement {
                kind: CheckedStatementKind::For {
                    from,
                    to,
                    step: step.into_constant(),
                    x,
                    y,
                },
                start,
                end,
            })
        }
        StatementKind::Config { key, value } => {
            let value = analyze_config_value(value)?;
            Ok(CheckedStatement {
                kind: CheckedStatementKind::Config { key, value },
                start,
                end,
            })
        }
    }
}

pub enum FoldedExpression {
    Constant {
        value: f64,
        start: Offset,
        end: Offset,
    },
    Dynamic(Expression),
}

impl FoldedExpression {
    fn constant(&self) -> Option<f64> {
        match self {
            Self::Constant { value, .. } => Some(*value),
            Self::Dynamic(_) => None,
        }
    }

    fn into_expression(self) -> Expression {
        match self {
            Self::Constant { value, start, end } => Expression {
                kind: ExpressionKind::Number(value),
                start,
                end,
            },
            Self::Dynamic(expression) => expression,
        }
    }

    fn span(&self) -> (Offset, Offset) {
        match self {
            Self::Constant { start, end, .. } => (Offset(start.0), Offset(end.0)),
            Self::Dynamic(expression) => (Offset(expression.start.0), Offset(expression.end.0)),
        }
    }

    fn into_constant(&self) -> f64 {
        match self {
            Self::Constant { value, .. } => value.clone(),
            Self::Dynamic(_) => {
                unreachable!("{}", &"[Internal] <Semantic> constant_required expression must be constant".magenta())
            }
        }
    }
}

pub fn analyze_expression(
    exp: Expression,
    constant_required: bool,
) -> Result<FoldedExpression, SemanticError> {
    let folded = fold_expression(exp).map_err(|error| SemanticError {
        kind: SemanticErrorKind::ConstantEvaluation(error.kind),
        start: error.start,
        end: error.end,
    })?;

    if folded.constant().is_none() && constant_required {
        let expression = match &folded {
            FoldedExpression::Dynamic(expression) => expression,
            FoldedExpression::Constant { .. } => unreachable!(),
        };
        let (start, end) = find_t_span(expression).unwrap_or_else(|| folded.span());

        return Err(SemanticError {
            kind: SemanticErrorKind::TNotAllowedHere,
            start,
            end,
        });
    }

    Ok(folded)
}

pub fn fold_expression(exp: Expression) -> Result<FoldedExpression, EvaluationError> {
    let start = exp.start;
    let end = exp.end;

    match exp.kind {
        ExpressionKind::Number(value) => {
            if !value.is_finite() {
                return Err(EvaluationError {
                    kind: EvaluationErrorKind::NonFiniteResult,
                    start,
                    end,
                });
            }

            Ok(FoldedExpression::Constant { value, start, end })
        }
        ExpressionKind::Pi => Ok(FoldedExpression::Constant {
            value: std::f64::consts::PI,
            start,
            end,
        }),
        ExpressionKind::E => Ok(FoldedExpression::Constant {
            value: std::f64::consts::E,
            start,
            end,
        }),
        ExpressionKind::T => Ok(FoldedExpression::Dynamic(Expression {
            kind: ExpressionKind::T,
            start,
            end,
        })),
        ExpressionKind::Unary { op, operand } => {
            let operand = fold_expression(*operand)?;

            match operand.constant() {
                Some(value) => {
                    let value = match op {
                        UnaryOp::Minus => -value,
                    };

                    if !value.is_finite() {
                        return Err(EvaluationError {
                            kind: EvaluationErrorKind::NonFiniteResult,
                            start,
                            end,
                        });
                    }

                    Ok(FoldedExpression::Constant { value, start, end })
                }
                None => Ok(FoldedExpression::Dynamic(Expression {
                    kind: ExpressionKind::Unary {
                        op,
                        operand: Box::new(operand.into_expression()),
                    },
                    start,
                    end,
                })),
            }
        }

        ExpressionKind::Binary { left, op, right } => {
            let left = fold_expression(*left)?;
            let right = fold_expression(*right)?;

            let left_value = left.constant();
            let right_value = right.constant();

            if matches!(op, BinaryOp::Divide) && right_value == Some(0.0) {
                let (start, end) = right.span();
                return Err(EvaluationError {
                    kind: EvaluationErrorKind::DivisionByZero,
                    start,
                    end,
                });
            }

            match (left_value, right_value) {
                (Some(left_value), Some(right_value)) => {
                    let result = match op {
                        BinaryOp::Divide => left_value / right_value,
                        BinaryOp::Minus => left_value - right_value,
                        BinaryOp::Multiply => left_value * right_value,
                        BinaryOp::Plus => left_value + right_value,
                        BinaryOp::Power => left_value.powf(right_value),
                    };

                    if !result.is_finite() {
                        return Err(EvaluationError {
                            kind: EvaluationErrorKind::NonFiniteResult,
                            start,
                            end,
                        });
                    }

                    Ok(FoldedExpression::Constant {
                        value: result,
                        start,
                        end,
                    })
                }
                _ => Ok(FoldedExpression::Dynamic(Expression {
                    kind: ExpressionKind::Binary {
                        left: Box::new(left.into_expression()),
                        op,
                        right: Box::new(right.into_expression()),
                    },
                    start,
                    end,
                })),
            }
        }
        ExpressionKind::Call { function, argument } => {
            let argument = fold_expression(*argument)?;

            match argument.constant() {
                Some(value) => {
                    let value = match function {
                        Function::Cos => value.cos(),
                        Function::Sin => value.sin(),
                        Function::Tan => value.tan(),
                        Function::Exp => value.exp(),
                        Function::Ln => {
                            if value <= 0.0 {
                                let (start, end) = argument.span();
                                return Err(EvaluationError {
                                    kind: EvaluationErrorKind::FunctionDomain,
                                    start,
                                    end,
                                });
                            }

                            value.ln()
                        }
                        Function::Sqrt => {
                            if value < 0.0 {
                                let (start, end) = argument.span();
                                return Err(EvaluationError {
                                    kind: EvaluationErrorKind::FunctionDomain,
                                    start,
                                    end,
                                });
                            }
                            value.sqrt()
                        }
                    };

                    if !value.is_finite() {
                        return Err(EvaluationError {
                            kind: EvaluationErrorKind::NonFiniteResult,
                            start,
                            end,
                        });
                    }

                    Ok(FoldedExpression::Constant { value, start, end })
                }
                None => Ok(FoldedExpression::Dynamic(Expression {
                    kind: ExpressionKind::Call {
                        function,
                        argument: Box::new(argument.into_expression()),
                    },
                    start,
                    end,
                })),
            }
        }
    }
}

fn analyze_config_value(value: ConfigValue) -> Result<CheckedConfigValue, SemanticError> {
    match value {
        ConfigValue::Expression(expression) => {
            let expression = analyze_expression(expression, true)?;

            Ok(CheckedConfigValue::Constant(CheckedNumber {
                value: expression.into_constant(),
                start: expression.span().0,
                end: expression.span().1,
            }))
        }

        ConfigValue::String(value) => Ok(CheckedConfigValue::String(value)),

        ConfigValue::Tuple2(first, second) => {
            let first = analyze_expression(first, true)?;

            let second = analyze_expression(second, true)?;

            Ok(CheckedConfigValue::Tuple2(
                CheckedNumber {
                    value: first.into_constant(),
                    start: first.span().0,
                    end: first.span().1,
                },
                CheckedNumber {
                    value: second.into_constant(),
                    start: second.span().0,
                    end: second.span().1,
                },
            ))
        }

        ConfigValue::Tuple4(first, second, third, fourth) => {
            let first = analyze_expression(first, true)?;

            let second = analyze_expression(second, true)?;

            let third = analyze_expression(third, true)?;

            let fourth = analyze_expression(fourth, true)?;

            Ok(CheckedConfigValue::Tuple4(
                CheckedNumber {
                    value: first.into_constant(),
                    start: first.span().0,
                    end: first.span().1,
                },
                CheckedNumber {
                    value: second.into_constant(),
                    start: second.span().0,
                    end: second.span().1,
                },
                CheckedNumber {
                    value: third.into_constant(),
                    start: third.span().0,
                    end: third.span().1,
                },
                CheckedNumber {
                    value: fourth.into_constant(),
                    start: fourth.span().0,
                    end: fourth.span().1,
                },
            ))
        }
    }
}

fn find_t_span(expression: &Expression) -> Option<(Offset, Offset)> {
    match &expression.kind {
        ExpressionKind::T => Some((Offset(expression.start.0), Offset(expression.end.0))),
        ExpressionKind::Unary { operand, .. } => find_t_span(operand),
        ExpressionKind::Binary { left, right, .. } => {
            find_t_span(left).or_else(|| find_t_span(right))
        }
        ExpressionKind::Call { argument, .. } => find_t_span(argument),
        ExpressionKind::Number(_) | ExpressionKind::Pi | ExpressionKind::E => None,
    }
}
