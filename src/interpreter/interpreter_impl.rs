use crate::{
    diagnostics::{DiagnosticBag, DiagnosticLevel, Module},
    interpreter::{SVGString, color_string::ColorString},
    parser::ast::{BinaryOp, ConfigKey, Expression, ExpressionKind, Function, UnaryOp},
    sema::ir::{CheckedConfigValue, CheckedStatement},
    source::Offset,
};
use std::fmt::Write;

const DEFAULT_MAX_STEP: usize = 1024;

struct ConfigTable {
    max_step: usize,
    canvas_padding: [f64; 4],
    fill: ColorString,
    stroke: usize,
    background: ColorString,
    accuracy: usize,
}

impl Default for ConfigTable {
    fn default() -> Self {
        Self {
            background: ColorString::white(),
            accuracy: 2,
            canvas_padding: [1.0, 1.0, 1.0, 1.0],
            max_step: DEFAULT_MAX_STEP,
            fill: ColorString::black(),
            stroke: 1,
        }
    }
}

pub struct Interpreter<'d> {
    diagnostics: &'d mut DiagnosticBag,
    // Runtime status
    config: ConfigTable,
    config_stage: bool,
    origin: (f64, f64),
    rotate: f64,
    scale: (f64, f64),
    // The buffer for output
    points: Vec<Point>,
}

struct Point {
    color: ColorString,
    stroke: usize,
    position: (f64, f64),
}

impl<'d> Interpreter<'d> {
    pub fn new(diagnostics: &'d mut DiagnosticBag) -> Self {
        Self {
            diagnostics,
            config: ConfigTable::default(),
            origin: (0.0, 0.0),
            rotate: 0.0,
            scale: (1.0, 1.0),
            points: vec![],
            config_stage: false,
        }
    }

    pub fn execute(&mut self, stmt: CheckedStatement) {
        let CheckedStatement { kind, start, end } = stmt;

        match kind {
            crate::sema::ir::CheckedStatementKind::Origin { x, y } => self.set_origin(x, y),
            crate::sema::ir::CheckedStatementKind::Scale { x, y } => self.set_scale(x, y),
            crate::sema::ir::CheckedStatementKind::Rot { angle } => self.set_rotate(angle),
            crate::sema::ir::CheckedStatementKind::For {
                from,
                to,
                step,
                x,
                y,
            } => self.for_draw(start, end, from, to, step, x, y),
            crate::sema::ir::CheckedStatementKind::Config { key, value } => {
                self.set_config(start, end, key, value)
            }
        }
    }

    fn set_origin(&mut self, x: f64, y: f64) {
        self.origin = (x, y);
    }

    fn set_scale(&mut self, x: f64, y: f64) {
        self.scale = (x, y);
    }

    fn set_rotate(&mut self, angle: f64) {
        self.rotate = angle;
    }

    fn for_draw(
        &mut self,
        start: Offset,
        end: Offset,
        from: f64,
        to: f64,
        step: f64,
        x: Expression,
        y: Expression,
    ) {
        let max_step = self.config.max_step;

        if (step > 0.0 && from > to) || (step < 0.0 && from < to) {
            self.report_runtime_issue(
                RuntimeIssue {
                    kind: RuntimeIssueKind::ForDrawButZeroTime,
                    start: Offset(start.0),
                    end: Offset(end.0),
                },
                DiagnosticLevel::Warning,
            );
            self.reset_config();
            return;
        }

        let mut t = from;
        let mut count = 0;

        loop {
            let in_range = if step > 0.0 { t <= to } else { t >= to };
            if !in_range {
                break;
            }

            if count >= max_step {
                self.report_runtime_issue(
                    RuntimeIssue {
                        kind: RuntimeIssueKind::LoopStepLimitExceeded,
                        start: Offset(start.0),
                        end: Offset(end.0),
                    },
                    DiagnosticLevel::Warning,
                );
                break;
            }

            let x_value = match execute_expression(t, &x) {
                Ok(value) => value,
                Err(issue) => {
                    self.report_runtime_issue(issue, DiagnosticLevel::Error);
                    break;
                }
            };
            let y_value = match execute_expression(t, &y) {
                Ok(value) => value,
                Err(issue) => {
                    self.report_runtime_issue(issue, DiagnosticLevel::Error);
                    break;
                }
            };

            let scaled_x = x_value * self.scale.0;
            let scaled_y = y_value * self.scale.1;
            let sin = self.rotate.sin();
            let cos = self.rotate.cos();
            let transformed_x = scaled_x * cos + scaled_y * sin + self.origin.0;
            let transformed_y = scaled_y * cos - scaled_x * sin + self.origin.1;

            if !transformed_x.is_finite() || !transformed_y.is_finite() {
                self.report_runtime_issue(
                    RuntimeIssue {
                        kind: RuntimeIssueKind::NonFiniteCoordinate,
                        start: Offset(start.0),
                        end: Offset(end.0),
                    },
                    DiagnosticLevel::Error,
                );
                break;
            }

            self.points.push(Point {
                color: self.config.fill.clone(),
                stroke: self.config.stroke,
                position: (transformed_x, transformed_y),
            });
            count += 1;

            if (step > 0.0 && t >= to) || (step < 0.0 && t <= to) {
                break;
            }

            let next_t = t + step;
            if !next_t.is_finite() {
                self.report_runtime_issue(
                    RuntimeIssue {
                        kind: RuntimeIssueKind::NonFiniteResult,
                        start: Offset(start.0),
                        end: Offset(end.0),
                    },
                    DiagnosticLevel::Error,
                );
                break;
            }

            t = next_t;
        }
        self.reset_config();
    }

    fn report_runtime_issue(&mut self, issue: RuntimeIssue, level: DiagnosticLevel) {
        self.diagnostics.add(
            (issue.start, issue.end),
            Module::Interpreter,
            level,
            runtime_issue_message(&issue.kind),
        );
    }

    fn reset_config(&mut self) {
        if self.config_stage {
            let default = ConfigTable::default();
            self.config.fill = default.fill;
            self.config.max_step = default.max_step;
            self.config.stroke = default.stroke;
            self.config_stage = false;
        }
    }

    fn set_config(
        &mut self,
        start: Offset,
        end: Offset,
        key: ConfigKey,
        value: CheckedConfigValue,
    ) {
        let is_integer = |value: f64| value.is_finite() && value.fract() == 0.0;

        match key {
            ConfigKey::MaxStep => {
                self.config.max_step = match value {
                    CheckedConfigValue::Constant(checked_number)
                        if is_integer(checked_number.value)
                            && checked_number.value > 0.0
                            && checked_number.value < usize::MAX as f64 =>
                    {
                        checked_number.value as usize
                    }
                    CheckedConfigValue::Constant(checked_number) => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start: checked_number.start,
                                end: checked_number.end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        DEFAULT_MAX_STEP
                    }
                    _ => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start,
                                end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        DEFAULT_MAX_STEP
                    }
                };
                self.config_stage = true;
            }
            ConfigKey::CanvasPadding => match value {
                CheckedConfigValue::Constant(number) if is_integer(number.value) => {
                    self.config.canvas_padding = [number.value; 4]
                }
                CheckedConfigValue::Constant(number) => {
                    self.report_runtime_issue(
                        RuntimeIssue {
                            kind: RuntimeIssueKind::InvalidConfigValue,
                            start: number.start,
                            end: number.end,
                        },
                        DiagnosticLevel::Warning,
                    );
                    self.config.canvas_padding = ConfigTable::default().canvas_padding;
                }
                CheckedConfigValue::Tuple2(x, y) => {
                    if let Some(number) = [&x, &y]
                        .into_iter()
                        .find(|number| !is_integer(number.value))
                    {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start: number.start,
                                end: number.end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        self.config.canvas_padding = ConfigTable::default().canvas_padding;
                    } else {
                        self.config.canvas_padding = [x.value, y.value, x.value, y.value];
                    }
                }
                CheckedConfigValue::Tuple4(a, b, c, d) => {
                    if let Some(number) = [&a, &b, &c, &d]
                        .into_iter()
                        .find(|number| !is_integer(number.value))
                    {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start: number.start,
                                end: number.end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        self.config.canvas_padding = ConfigTable::default().canvas_padding;
                    } else {
                        self.config.canvas_padding = [a.value, b.value, c.value, d.value];
                    }
                }
                _ => {
                    self.report_runtime_issue(
                        RuntimeIssue {
                            kind: RuntimeIssueKind::InvalidConfigValue,
                            start,
                            end,
                        },
                        DiagnosticLevel::Warning,
                    );
                    self.config.canvas_padding = ConfigTable::default().canvas_padding;
                }
            },
            ConfigKey::Fill => match value {
                CheckedConfigValue::String(s) => {
                    let color_string = match ColorString::new(&s) {
                        Ok(v) => v,
                        Err(_) => {
                            self.report_runtime_issue(
                                RuntimeIssue {
                                    kind: RuntimeIssueKind::InvalidConfigValue,
                                    start,
                                    end,
                                },
                                DiagnosticLevel::Warning,
                            );
                            return;
                        }
                    };
                    self.config.fill = color_string;
                    self.config_stage = true;
                }
                _ => self.report_runtime_issue(
                    RuntimeIssue {
                        kind: RuntimeIssueKind::InvalidConfigValue,
                        start,
                        end,
                    },
                    DiagnosticLevel::Warning,
                ),
            },
            ConfigKey::Stroke => {
                self.config.stroke = match value {
                    CheckedConfigValue::Constant(number)
                        if is_integer(number.value)
                            && number.value > 0.0
                            && number.value < usize::MAX as f64 =>
                    {
                        number.value as usize
                    }
                    CheckedConfigValue::Constant(number) => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start: number.start,
                                end: number.end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        ConfigTable::default().stroke
                    }
                    _ => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start,
                                end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        ConfigTable::default().stroke
                    }
                };
                self.config_stage = true;
            }
            ConfigKey::Background => {
                self.config.background = match value {
                    CheckedConfigValue::String(value) => match ColorString::new(&value) {
                        Ok(color) => color,
                        Err(_) => {
                            self.report_runtime_issue(
                                RuntimeIssue {
                                    kind: RuntimeIssueKind::InvalidConfigValue,
                                    start,
                                    end,
                                },
                                DiagnosticLevel::Warning,
                            );
                            ConfigTable::default().background
                        }
                    },
                    _ => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start,
                                end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        ConfigTable::default().background
                    }
                };
            }
            ConfigKey::Accuracy => {
                self.config.accuracy = match value {
                    CheckedConfigValue::Constant(number)
                        if is_integer(number.value) && (0.0..=12.0).contains(&number.value) =>
                    {
                        number.value as usize
                    }
                    CheckedConfigValue::Constant(number) => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start: number.start,
                                end: number.end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        ConfigTable::default().accuracy
                    }
                    _ => {
                        self.report_runtime_issue(
                            RuntimeIssue {
                                kind: RuntimeIssueKind::InvalidConfigValue,
                                start,
                                end,
                            },
                            DiagnosticLevel::Warning,
                        );
                        ConfigTable::default().accuracy
                    }
                };
            }
        }
    }

    pub fn finish(&mut self) -> SVGString {
        let (min_x, max_x, min_y, max_y) = match self.points.split_first() {
            Some((first, rest)) => rest.iter().fold(
                (
                    first.position.0,
                    first.position.0,
                    first.position.1,
                    first.position.1,
                ),
                |(min_x, max_x, min_y, max_y), point| {
                    let (x, y) = point.position;
                    (min_x.min(x), max_x.max(x), min_y.min(y), max_y.max(y))
                },
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };
        let [top, right, bottom, left] = self.config.canvas_padding;
        let x = min_x - left;
        let y = min_y - top;
        let width = max_x - min_x + left + right;
        let height = max_y - min_y + top + bottom;

        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            self.report_runtime_issue(
                RuntimeIssue {
                    kind: RuntimeIssueKind::InvalidCanvasSize,
                    start: Offset(0),
                    end: Offset(0),
                },
                DiagnosticLevel::Error,
            );
            return String::new();
        }

        let precision = self.config.accuracy;
        let number = |value: f64| format!("{:.*}", precision, value);
        let mut svg = String::new();

        writeln!(
            svg,
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}">"#,
            number(x),
            number(y),
            number(width),
            number(height),
        )
        .unwrap();
        writeln!(
            svg,
            r#"  <rect x="{}" y="{}" width="{}" height="{}" fill="{}" />"#,
            number(x),
            number(y),
            number(width),
            number(height),
            self.config.background.as_str(),
        )
        .unwrap();

        for point in &self.points {
            writeln!(
                svg,
                r#"  <circle cx="{}" cy="{}" r="{}" fill="{}" />"#,
                number(point.position.0),
                number(point.position.1),
                number(point.stroke as f64 / 2.0),
                point.color.as_str(),
            )
            .unwrap();
        }

        svg.push_str("</svg>\n");
        svg
    }
}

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

fn runtime_issue_message(kind: &RuntimeIssueKind) -> String {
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
        RuntimeIssueKind::InvalidCanvasSize => "Canvas width and height must be positive".into(),
        RuntimeIssueKind::NonFiniteCoordinate => {
            "Coordinate transformation produced a non-finite value".into()
        }
        RuntimeIssueKind::InvalidConfigValue => {
            "Invalid configuration value; using the default".into()
        }
        RuntimeIssueKind::ForDrawButZeroTime => "FOR loop but zero time".into(),
    }
}

fn execute_expression(t: f64, exp: &Expression) -> Result<f64, RuntimeIssue> {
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
