use colored::Colorize;

use crate::{
    diagnostics::{DiagnosticBag, DiagnosticLevel, Module},
    parser::ast::{
        self, BinaryOp, ConfigValue, Expression, ExpressionKind, Function, Program, Statement,
        StatementKind, UnaryOp,
    },
    scanner::token::{self, SpannedToken, Token},
    source::Offset,
};

pub struct Parser<'tokens, 'diagnostics> {
    tokens: &'tokens [SpannedToken],
    current: usize,
    diagnostics: &'diagnostics mut DiagnosticBag,
}

impl<'t, 'd> Parser<'t, 'd> {
    pub(super) fn new(tokens: &'t [SpannedToken], diagnostics: &'d mut DiagnosticBag) -> Self {
        Self {
            tokens,
            current: 0,
            diagnostics,
        }
    }

    // Token operation
    /// Get the current [SpannedToken]
    fn current(&self) -> &SpannedToken {
        self.tokens
            .get(self.current)
            .expect(&"[Internal] <Parser> Current out of the bound of tokens".magenta())
    }
    /// Make the pointer to the [SpannedToken] go to the next one
    fn advance(&mut self) {
        if !self.at_eof() {
            self.current += 1;
        }
    }
    /// Check if or not the token is the current one
    fn at(&self, token: &Token) -> bool {
        &self.current().tok == token
    }
    /// If the token is the current one, advance a step
    fn consume(&mut self, token: &Token) -> bool {
        if self.at(token) {
            self.advance();
            true
        } else {
            false
        }
    }
    /// If the token is the current one, advanced a step, or add an error into [DiagnosticBag]
    fn expect(&mut self, token: &Token, message: &str) -> bool {
        if self.consume(token) {
            true
        } else {
            self.report_error(message);

            false
        }
    }
    fn at_eof(&self) -> bool {
        matches!(self.current().tok, Token::EOF)
    }

    // Error handle
    fn report_error(&mut self, message: impl Into<String>) {
        self.report_error_at(self.current().start, self.current().end, message);
    }

    fn report_error_at(&mut self, start: Offset, end: Offset, message: impl Into<String>) {
        self.diagnostics.add(
            (start, end),
            Module::Parser,
            DiagnosticLevel::Error,
            message.into(),
        );
    }
    fn synchronize_statement(&mut self) {
        while !self.at_eof() {
            // Current error statement ends here
            if self.consume(&Token::Semicolon) {
                return;
            }

            // Maybe just forget semicolon. Keep the next statement
            if matches!(
                self.current().tok,
                Token::Origin | Token::Scale | Token::Rot | Token::For | Token::Config
            ) {
                return;
            }

            self.advance();
        }
    }

    pub(super) fn parse_program(&mut self) -> Program {
        let mut statements = Vec::new();

        while !self.at_eof() {
            let Some(statement) = self.parse_statement() else {
                self.synchronize_statement();
                continue;
            };

            if !self.consume(&Token::Semicolon) {
                self.report_error_at(statement.end, statement.end, "Expected ';' after statement");
                self.synchronize_statement();
                continue;
            }

            statements.push(statement);
        }

        Program { statements }
    }

    // Statement
    fn parse_statement(&mut self) -> Option<Statement> {
        match &self.current().tok {
            Token::Origin => self.parse_origin_statement(),
            Token::Scale => self.parse_scale_statement(),
            Token::Rot => self.parse_rot_statement(),
            Token::For => self.parse_for_statement(),
            Token::Config => self.parse_config_statement(),
            Token::EOF => None,
            _ => {
                self.report_error("Expected a statement");
                None
            }
        }
    }
    fn parse_origin_statement(&mut self) -> Option<Statement> {
        let start = Offset(self.current().start.0);

        self.advance();
        if !self.expect(&Token::Is, "Expected 'IS' after 'ORIGIN'") {
            return None;
        }
        if !self.expect(&Token::LeftParen, "Expected '(' after 'IS'") {
            return None;
        }

        // Handle errors in parse_expression()
        let x = self.parse_expression()?;

        if !self.expect(&Token::Comma, "Expected ',' after x expression") {
            return None;
        }

        let y = self.parse_expression()?;
        let end = Offset(self.current().end.0);

        if !self.expect(&Token::RightParen, "Expected ')' after y expression") {
            return None;
        }

        Some(Statement {
            kind: StatementKind::Origin { x, y },
            start,
            end,
        })
    }
    fn parse_scale_statement(&mut self) -> Option<Statement> {
        let start = Offset(self.current().start.0);

        self.advance();
        if !self.expect(&Token::Is, "Expected 'IS' after 'Scale'") {
            return None;
        }
        if !self.expect(&Token::LeftParen, "Expected '(' after 'IS'") {
            return None;
        }

        // Handle errors in parse_expression()
        let x = self.parse_expression()?;

        if !self.expect(&Token::Comma, "Expected ',' after x expression") {
            return None;
        }

        let y = self.parse_expression()?;
        let end = Offset(self.current().end.0);

        if !self.expect(&Token::RightParen, "Expected ')' after y expression") {
            return None;
        }

        Some(Statement {
            kind: StatementKind::Scale { x, y },
            start,
            end,
        })
    }
    fn parse_rot_statement(&mut self) -> Option<Statement> {
        let start = Offset(self.current().start.0);

        self.advance();
        if !self.expect(&Token::Is, "Expected 'IS' after 'Rot'") {
            return None;
        }

        // Handle errors in parse_expression()
        let angle = self.parse_expression()?;

        let end = Offset(angle.end.0);

        Some(Statement {
            kind: StatementKind::Rot { angle },
            start,
            end,
        })
    }
    fn parse_for_statement(&mut self) -> Option<Statement> {
        let start = Offset(self.current().start.0);

        self.advance();
        if !self.expect(&Token::T, "Expected 'T' after 'FOR'") {
            return None;
        }

        if !self.expect(&Token::From, "Expected 'FROM' after 'T'") {
            return None;
        }

        let from = self.parse_expression()?;

        if !self.expect(&Token::To, "Expected 'TO' after FROM Expression") {
            return None;
        }

        let to = self.parse_expression()?;

        if !self.expect(&Token::Step, "Expected 'STEP' after TO Expression") {
            return None;
        }

        let step = self.parse_expression()?;

        if !self.expect(&Token::Draw, "Expected 'DRAW' after STEP Expression") {
            return None;
        }
        if !self.expect(&Token::LeftParen, "Expected '(' after 'DRAW'") {
            return None;
        }

        let x = self.parse_expression()?;

        if !self.expect(&Token::Comma, "Expected ',' after x Expression") {
            return None;
        }

        let y = self.parse_expression()?;
        let end = Offset(self.current().end.0);

        if !self.expect(&Token::RightParen, "Expected ')' after y Expression") {
            return None;
        }

        Some(Statement {
            kind: StatementKind::For {
                from,
                to,
                step,
                x,
                y,
            },
            start,
            end,
        })
    }
    fn parse_config_statement(&mut self) -> Option<Statement> {
        let start = Offset(self.current().start.0);
        self.advance();

        let key = match &self.current().tok {
            Token::ConfigKey(key) => match key {
                token::ConfigKey::MaxStep => ast::ConfigKey::MaxStep,
                token::ConfigKey::CanvasPadding => ast::ConfigKey::CanvasPadding,
                token::ConfigKey::Fill => ast::ConfigKey::Fill,
                token::ConfigKey::Stroke => ast::ConfigKey::Stroke,
                token::ConfigKey::Background => ast::ConfigKey::Background,
                token::ConfigKey::Accuracy => ast::ConfigKey::Accuracy,
            },
            _ => {
                self.report_error("Expected config key after 'CONFIG'");
                return None;
            }
        };

        self.advance();

        if !self.expect(&Token::Is, "Expected 'IS' after config key") {
            return None;
        }

        let value = self.parse_config_value()?;

        // parse_config_value 成功时至少消费一个 token。
        let end = Offset(self.tokens[self.current - 1].end.0);

        Some(Statement {
            kind: StatementKind::Config { key, value },
            start,
            end,
        })
    }

    // Config
    fn parse_config_value(&mut self) -> Option<ConfigValue> {
        // String type
        if let Token::ConfigString(value) = &self.current().tok {
            let value = value.clone();
            self.advance();
            return Some(ConfigValue::String(value));
        }

        let has_top_level_comma = if self.at(&Token::LeftParen) {
            let mut depth = 0;
            let mut found = false;

            for token in &self.tokens[self.current..] {
                match token.tok {
                    Token::LeftParen => depth += 1,
                    Token::RightParen => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    Token::Comma if depth == 1 => {
                        found = true;
                        break;
                    }
                    Token::Semicolon | Token::EOF => break,
                    _ => {}
                }
            }

            found
        } else {
            false
        };

        if !has_top_level_comma {
            return self.parse_expression().map(ConfigValue::Expression);
        }

        self.advance();

        let first = self.parse_expression()?;

        if !self.expect(&Token::Comma, "Expected ',' after first tuple value") {
            return None;
        }

        let second = self.parse_expression()?;

        if self.consume(&Token::RightParen) {
            return Some(ConfigValue::Tuple2(first, second));
        }

        if !self.expect(
            &Token::Comma,
            "Expected ')' or ',' after second tuple value",
        ) {
            return None;
        }

        let third = self.parse_expression()?;

        if self.at(&Token::RightParen) {
            self.report_error("Config tuple must contain 2 or 4 values");
            self.advance();
            return None;
        }

        if !self.expect(&Token::Comma, "Expected ',' after third tuple value") {
            return None;
        }

        let fourth = self.parse_expression()?;

        if self.at(&Token::Comma) {
            self.report_error("Config tuple must contain 2 or 4 values");
            return None;
        }

        if !self.expect(&Token::RightParen, "Expected ')' after fourth tuple value") {
            return None;
        }

        Some(ConfigValue::Tuple4(first, second, third, fourth))
    }

    // Expression
    fn parse_expression(&mut self) -> Option<Expression> {
        let mut left = self.parse_term()?;

        loop {
            let operator = match &self.current().tok {
                Token::Plus => BinaryOp::Plus,
                Token::Minus => BinaryOp::Minus,
                _ => break,
            };

            self.advance();

            let right = self.parse_term()?;
            let start = Offset(left.start.0);
            let end = Offset(right.end.0);

            left = Expression {
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    op: operator,
                    right: Box::new(right),
                },
                start,
                end,
            };
        }

        Some(left)
    }
    fn parse_term(&mut self) -> Option<Expression> {
        let mut left = self.parse_factor()?;

        loop {
            let operator = match &self.current().tok {
                Token::Multiple => BinaryOp::Multiply,
                Token::Division => BinaryOp::Divide,
                _ => break,
            };

            self.advance();

            let right = self.parse_factor()?;
            let start = Offset(left.start.0);
            let end = Offset(right.end.0);

            left = Expression {
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    op: operator,
                    right: Box::new(right),
                },
                start,
                end,
            };
        }

        Some(left)
    }
    fn parse_factor(&mut self) -> Option<Expression> {
        match &self.current().tok {
            Token::Plus => {
                let start = Offset(self.current().start.0);
                self.advance();

                let mut expression = self.parse_factor()?;
                expression.start = start;
                Some(expression)
            }
            Token::Minus => {
                let start = Offset(self.current().start.0);
                self.advance();

                let operand = self.parse_factor()?;
                let end = Offset(operand.end.0);

                Some(Expression {
                    kind: ExpressionKind::Unary {
                        op: UnaryOp::Minus,
                        operand: Box::new(operand),
                    },
                    start,
                    end,
                })
            }
            _ => self.parse_component(),
        }
    }
    fn parse_component(&mut self) -> Option<Expression> {
        let left = self.parse_atom()?;

        if !self.consume(&Token::DoubleMultiple) {
            return Some(left);
        }

        let right = self.parse_component()?;
        let start = Offset(left.start.0);
        let end = Offset(right.end.0);

        Some(Expression {
            kind: ExpressionKind::Binary {
                left: Box::new(left),
                op: BinaryOp::Power,
                right: Box::new(right),
            },
            start,
            end,
        })
    }
    fn parse_atom(&mut self) -> Option<Expression> {
        let start = Offset(self.current().start.0);
        match &self.current().tok {
            Token::Number(n) => {
                let number = *n;
                let end = Offset(self.current().end.0);

                self.advance();

                Some(Expression {
                    kind: ExpressionKind::Number(number),
                    start,
                    end,
                })
            }
            Token::Pi => {
                let end = Offset(self.current().end.0);
                self.advance();

                Some(Expression {
                    kind: ExpressionKind::Pi,
                    start,
                    end,
                })
            }
            Token::E => {
                let end = Offset(self.current().end.0);
                self.advance();

                Some(Expression {
                    kind: ExpressionKind::E,
                    start,
                    end,
                })
            }
            Token::T => {
                let end = Offset(self.current().end.0);
                self.advance();

                Some(Expression {
                    kind: ExpressionKind::T,
                    start,
                    end,
                })
            }
            Token::Sin | Token::Cos | Token::Tan | Token::Sqrt | Token::Exp | Token::Ln => {
                let function = match &self.current().tok {
                    Token::Sin => Function::Sin,
                    Token::Cos => Function::Cos,
                    Token::Tan => Function::Tan,
                    Token::Sqrt => Function::Sqrt,
                    Token::Exp => Function::Exp,
                    Token::Ln => Function::Ln,
                    _ => unreachable!(),
                };

                self.advance();

                if !self.expect(&Token::LeftParen, "Expected '(' after function name") {
                    return None;
                }

                let argument = self.parse_expression()?;
                let end = Offset(self.current().end.0);

                if !self.expect(&Token::RightParen, "Expected ')' after function argument") {
                    return None;
                }

                Some(Expression {
                    kind: ExpressionKind::Call {
                        function,
                        argument: Box::new(argument),
                    },
                    start,
                    end,
                })
            }
            Token::LeftParen => {
                self.advance();

                let mut expression = self.parse_expression()?;
                let end = Offset(self.current().end.0);

                if !self.expect(&Token::RightParen, "Expected ')' after expression") {
                    return None;
                }

                expression.start = start;
                expression.end = end;

                Some(expression)
            }
            _ => {
                self.report_error("Expected an expression");
                None
            }
        }
    }
}
