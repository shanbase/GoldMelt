use crate::{
    ast::*,
    diagnostics::Diagnostic,
    lexer::{Kind, Token},
};

pub fn parse(tokens: Vec<Token>) -> Result<Program, Diagnostic> {
    Parser { tokens, cursor: 0 }.program()
}

struct Parser {
    tokens: Vec<Token>,
    cursor: usize,
}

impl Parser {
    fn program(mut self) -> Result<Program, Diagnostic> {
        let mut imports = Vec::new();
        let mut functions = Vec::new();
        self.skip_newlines();
        while self.at(&Kind::Import) {
            let span = self.advance().span;
            let name = self.take_name("expected package name after `import`")?;
            let alias = if self.consume(&Kind::As) {
                self.take_name("expected import alias after `as`")?
            } else {
                name.rsplit('.').next().unwrap_or(&name).to_owned()
            };
            imports.push(Import { name, alias, span });
            if !self.at(&Kind::Newline) && !self.at(&Kind::Eof) {
                return Err(self.error("E0107", "unexpected token after import", None));
            }
            self.skip_newlines();
        }
        while !self.at(&Kind::Eof) {
            functions.push(self.function()?);
            self.skip_newlines();
        }
        if functions.is_empty() {
            return Err(self.error("E0100", "expected at least one function", None));
        }
        Ok(Program { imports, functions })
    }

    fn function(&mut self) -> Result<Function, Diagnostic> {
        let mut doc_lines: Vec<String> = Vec::new();
        while let Kind::DocComment(text) = self.current().kind.clone() {
            doc_lines.push(text);
            self.advance();
        }
        let start = self
            .expect(
                &Kind::Fn,
                "expected a function declaration beginning with `def` or `fn`",
            )?
            .span;
        let name = self.take_name("expected function name")?;
        self.expect(&Kind::LParen, "expected `(` after function name")?;
        let mut parameters = Vec::new();
        if !self.at(&Kind::RParen) {
            loop {
                let token = self.current().clone();
                let param_name = self.take_name("expected parameter name")?;
                self.expect(&Kind::Colon, "expected `:` after parameter name")?;
                let ty = self.type_name()?;
                parameters.push(Parameter {
                    name: param_name,
                    ty,
                    span: token.span,
                });
                if !self.consume(&Kind::Comma) {
                    break;
                }
            }
        }
        self.expect(&Kind::RParen, "expected `)` after parameters")?;
        let return_type = if self.consume(&Kind::Arrow) {
            self.type_name()?
        } else {
            Type::Unit
        };
        self.expect(&Kind::Colon, "expected `:` before function body")?;
        let body = self.block()?;
        Ok(Function {
            name,
            parameters,
            return_type,
            body,
            native: false,
            span: start,
            doc: if doc_lines.is_empty() {
                None
            } else {
                Some(doc_lines.join("\n"))
            },
        })
    }

    fn type_name(&mut self) -> Result<Type, Diagnostic> {
        let token = self.current().clone();
        if self.consume(&Kind::LBrace) {
            let key = self.type_name()?;
            if key != Type::Str {
                return Err(Diagnostic {
                    code: "E0243",
                    message: "map keys must be `str`".to_owned(),
                    span: token.span,
                    help: Some("write map types like `{str: i64}`".to_owned()),
                });
            }
            self.expect(&Kind::Colon, "expected `:` after map key type")?;
            let value = self.type_name()?;
            self.expect(&Kind::RBrace, "expected `}` after map value type")?;
            return Type::map_of(value).ok_or_else(|| Diagnostic {
                code: "E0243",
                message: format!("map values of `{}` are not supported", value.source_name()),
                span: token.span,
                help: Some("map values can be i64, f64, bool, or str".to_owned()),
            });
        }
        if self.consume(&Kind::LBracket) {
            let element = self.type_name()?;
            self.expect(&Kind::RBracket, "expected `]` after array element type")?;
            return Type::array_of(element).ok_or_else(|| Diagnostic {
                code: "E0109",
                message: format!("arrays of `{}` are not supported", element.source_name()),
                span: token.span,
                help: Some("arrays can contain i64, f64, bool, or str values".to_owned()),
            });
        }
        let name = self.take_name("expected a type name")?;
        match name.as_str() {
            "i64" | "int" => Ok(Type::I64),
            "f64" | "float" => Ok(Type::F64),
            "bool" => Ok(Type::Bool),
            "str" | "string" => Ok(Type::Str),
            "unit" => Ok(Type::Unit),
            _ => Err(Diagnostic {
                code: "E0101",
                message: format!("unknown type `{name}`"),
                span: token.span,
                help: Some("supported types are i64, f64, bool, str, and unit".to_owned()),
            }),
        }
    }

    /// Parse the optional `elif`/`else` tail of an `if` statement. An
    /// `elif` chain desugars into nested `if` statements in the else body.
    fn else_chain(&mut self) -> Result<Vec<Statement>, Diagnostic> {
        self.skip_newlines();
        self.skip_docs();
        if self.at(&Kind::Elif) {
            let span = self.advance().span;
            let condition = self.expression(0)?;
            self.expect(&Kind::Colon, "expected `:` after elif condition")?;
            let then_body = self.block()?;
            let else_body = self.else_chain()?;
            return Ok(vec![Statement {
                kind: StatementKind::If {
                    condition,
                    then_body,
                    else_body,
                },
                span,
            }]);
        }
        if self.consume(&Kind::Else) {
            self.expect(&Kind::Colon, "expected `:` after else")?;
            return self.block();
        }
        Ok(Vec::new())
    }

    fn compound_operator(&self) -> Option<BinaryOp> {
        Some(match self.current().kind {
            Kind::PlusEq => BinaryOp::Add,
            Kind::MinusEq => BinaryOp::Subtract,
            Kind::StarEq => BinaryOp::Multiply,
            Kind::SlashEq => BinaryOp::Divide,
            Kind::PercentEq => BinaryOp::Remainder,
            _ => return None,
        })
    }

    fn block(&mut self) -> Result<Vec<Statement>, Diagnostic> {
        self.expect(&Kind::Newline, "expected a newline after `:`")?;
        self.skip_docs();
        self.expect(&Kind::Indent, "expected an indented block")?;
        self.skip_newlines();
        self.skip_docs();
        let mut statements = Vec::new();
        while !self.at(&Kind::Dedent) && !self.at(&Kind::Eof) {
            statements.push(self.statement()?);
            self.skip_newlines();
            self.skip_docs();
        }
        self.expect(&Kind::Dedent, "expected the block to end")?;
        if statements.is_empty() {
            return Err(self.error(
                "E0102",
                "block cannot be empty",
                Some("add a statement or return"),
            ));
        }
        Ok(statements)
    }

    fn statement(&mut self) -> Result<Statement, Diagnostic> {
        let span = self.current().span;
        let binding = matches!(&self.current().kind, Kind::Name(_))
            && self.tokens.get(self.cursor + 1).is_some_and(|token| {
                matches!(
                    &token.kind,
                    Kind::Colon
                        | Kind::Equal
                        | Kind::PlusEq
                        | Kind::MinusEq
                        | Kind::StarEq
                        | Kind::SlashEq
                        | Kind::PercentEq
                )
            });
        let kind = if self.at(&Kind::Let) {
            self.advance();
            let name = self.take_name("expected variable name")?;
            let annotation = if self.consume(&Kind::Colon) {
                Some(self.type_name()?)
            } else {
                None
            };
            self.expect(&Kind::Equal, "expected `=` in variable declaration")?;
            StatementKind::Let {
                name,
                annotation,
                value: self.expression(0)?,
            }
        } else if binding {
            let name = self.take_name("expected variable name")?;
            if self.consume(&Kind::Colon) {
                let annotation = Some(self.type_name()?);
                self.expect(&Kind::Equal, "expected `=` in variable declaration")?;
                StatementKind::Let {
                    name,
                    annotation,
                    value: self.expression(0)?,
                }
            } else if self.consume(&Kind::Equal) {
                StatementKind::Assign {
                    name,
                    value: self.expression(0)?,
                }
            } else if let Some(op) = self.compound_operator() {
                // `name op= value` desugars to `name = name op value`.
                self.advance();
                let current = Expression {
                    kind: ExpressionKind::Name(name.clone()),
                    span,
                };
                StatementKind::Assign {
                    name,
                    value: Expression {
                        kind: ExpressionKind::Binary {
                            left: Box::new(current),
                            op,
                            right: Box::new(self.expression(0)?),
                        },
                        span,
                    },
                }
            } else {
                return Err(self.error(
                    "E0112",
                    "expected `=`, `:`, or a compound assignment operator such as `+=`",
                    None,
                ));
            }
        } else if self.consume(&Kind::Return) {
            StatementKind::Return(if self.at(&Kind::Newline) {
                None
            } else {
                Some(self.expression(0)?)
            })
        } else if self.consume(&Kind::If) {
            let condition = self.expression(0)?;
            self.expect(&Kind::Colon, "expected `:` after if condition")?;
            let then_body = self.block()?;
            let else_body = self.else_chain()?;
            StatementKind::If {
                condition,
                then_body,
                else_body,
            }
        } else if self.consume(&Kind::While) {
            let condition = self.expression(0)?;
            self.expect(&Kind::Colon, "expected `:` after while condition")?;
            StatementKind::While {
                condition,
                body: self.block()?,
            }
        } else if self.consume(&Kind::For) {
            let variable = self.take_name("expected loop variable after `for`")?;
            self.expect(&Kind::In, "expected `in` after loop variable")?;
            let first = self.expression(0)?;
            if self.consume(&Kind::Colon) {
                StatementKind::ForEach {
                    variable,
                    iterable: first,
                    body: self.block()?,
                }
            } else {
                let inclusive = if self.consume(&Kind::DotDotEq) {
                    true
                } else {
                    self.expect(&Kind::DotDot, "expected `..` or `..=` between range bounds")?;
                    false
                };
                let end = self.expression(0)?;
                self.expect(&Kind::Colon, "expected `:` after range")?;
                StatementKind::ForRange {
                    variable,
                    start: first,
                    end,
                    inclusive,
                    body: self.block()?,
                }
            }
        } else if self.consume(&Kind::Break) {
            StatementKind::Break
        } else if self.consume(&Kind::Continue) {
            StatementKind::Continue
        } else {
            let expression = self.expression(0)?;
            if let Some(op) = self.compound_operator() {
                self.advance();
                let target = expression.clone();
                let combined = Expression {
                    kind: ExpressionKind::Binary {
                        left: Box::new(target),
                        op,
                        right: Box::new(self.expression(0)?),
                    },
                    span,
                };
                if let ExpressionKind::Index { array, index } = expression.kind {
                    StatementKind::IndexAssign {
                        array: *array,
                        index: *index,
                        value: combined,
                    }
                } else {
                    return Err(self.error(
                        "E0111",
                        "compound assignment requires a variable or array element",
                        None,
                    ));
                }
            } else if self.consume(&Kind::Equal) {
                if let ExpressionKind::Index { array, index } = expression.kind {
                    StatementKind::IndexAssign {
                        array: *array,
                        index: *index,
                        value: self.expression(0)?,
                    }
                } else {
                    return Err(self.error(
                        "E0110",
                        "only a variable or array element can be assigned",
                        None,
                    ));
                }
            } else {
                if let ExpressionKind::Call { name, arguments } = expression.kind.clone() {
                    if name == "print" && !arguments.is_empty() {
                        StatementKind::Print(arguments)
                    } else {
                        StatementKind::Expr(expression)
                    }
                } else {
                    StatementKind::Expr(expression)
                }
            }
        };
        let compound = matches!(
            &kind,
            StatementKind::If { .. }
                | StatementKind::While { .. }
                | StatementKind::ForRange { .. }
                | StatementKind::ForEach { .. }
        );
        if !compound && !self.at(&Kind::Newline) && !self.at(&Kind::Dedent) && !self.at(&Kind::Eof)
        {
            return Err(self.error("E0103", "unexpected token after statement", None));
        }
        Ok(Statement { kind, span })
    }

    fn expression(&mut self, min_precedence: u8) -> Result<Expression, Diagnostic> {
        let mut left = self.prefix()?;
        loop {
            if min_precedence <= 11 && self.consume(&Kind::LBracket) {
                let index = self.expression(0)?;
                self.expect(&Kind::RBracket, "expected `]` after array index")?;
                let span = left.span;
                left = Expression {
                    kind: ExpressionKind::Index {
                        array: Box::new(left),
                        index: Box::new(index),
                    },
                    span,
                };
                continue;
            }
            let Some((op, precedence)) = self.binary_operator() else {
                break;
            };
            if precedence < min_precedence {
                break;
            }
            let span = self.current().span;
            self.advance();
            let right = self.expression(precedence + 1)?;
            left = Expression {
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    op,
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn prefix(&mut self) -> Result<Expression, Diagnostic> {
        let token = self.current().clone();
        let kind = match token.kind {
            Kind::Integer(value) => {
                self.advance();
                ExpressionKind::Integer(value)
            }
            Kind::Float(value) => {
                self.advance();
                ExpressionKind::Float(value)
            }
            Kind::Interpolated(parts) => {
                self.advance();
                let mut result: Option<Expression> = None;
                for part in parts {
                    let piece = match part {
                        crate::lexer::InterpPart::Lit(text) => Expression {
                            kind: ExpressionKind::String(text),
                            span: token.span,
                        },
                        crate::lexer::InterpPart::Hole(source) => Expression {
                            kind: ExpressionKind::Call {
                                name: "__gold_interp_str".to_owned(),
                                arguments: vec![self.parse_hole_expression(&source, token.span)?],
                            },
                            span: token.span,
                        },
                    };
                    result = Some(match result {
                        None => piece,
                        Some(left) => Expression {
                            kind: ExpressionKind::Binary {
                                left: Box::new(left),
                                op: BinaryOp::Add,
                                right: Box::new(piece),
                            },
                            span: token.span,
                        },
                    });
                }
                match result {
                    Some(expression) => expression.kind,
                    None => ExpressionKind::String(String::new()),
                }
            }
            Kind::String(value) => {
                self.advance();
                ExpressionKind::String(value)
            }
            Kind::LBracket => {
                self.advance();
                let mut elements = Vec::new();
                if !self.at(&Kind::RBracket) {
                    loop {
                        elements.push(self.expression(0)?);
                        if !self.consume(&Kind::Comma) {
                            break;
                        }
                        if self.at(&Kind::RBracket) {
                            break;
                        }
                    }
                }
                self.expect(&Kind::RBracket, "expected `]` after array elements")?;
                ExpressionKind::Array(elements)
            }
            Kind::LBrace => {
                self.advance();
                let mut entries = Vec::new();
                if !self.at(&Kind::RBrace) {
                    loop {
                        let key = self.expression(0)?;
                        self.expect(&Kind::Colon, "expected `:` after map key")?;
                        let value = self.expression(0)?;
                        entries.push((key, value));
                        if !self.consume(&Kind::Comma) {
                            break;
                        }
                        if self.at(&Kind::RBrace) {
                            break;
                        }
                    }
                }
                self.expect(&Kind::RBrace, "expected `}` after map entries")?;
                ExpressionKind::Map(entries)
            }
            Kind::True => {
                self.advance();
                ExpressionKind::Bool(true)
            }
            Kind::False => {
                self.advance();
                ExpressionKind::Bool(false)
            }
            Kind::Minus => {
                self.advance();
                ExpressionKind::Unary {
                    op: UnaryOp::Negate,
                    value: Box::new(self.expression(11)?),
                }
            }
            Kind::Not => {
                self.advance();
                ExpressionKind::Unary {
                    op: UnaryOp::Not,
                    value: Box::new(self.expression(11)?),
                }
            }
            Kind::Tilde => {
                self.advance();
                ExpressionKind::Unary {
                    op: UnaryOp::BitNot,
                    value: Box::new(self.expression(11)?),
                }
            }
            Kind::Name(name) => {
                self.advance();
                let mut qualified_name = name;
                while self.consume(&Kind::Dot) {
                    qualified_name.push('.');
                    qualified_name.push_str(&self.take_name("expected name after `.`")?);
                }
                if self.consume(&Kind::LParen) {
                    let mut arguments = Vec::new();
                    if !self.at(&Kind::RParen) {
                        loop {
                            arguments.push(self.expression(0)?);
                            if !self.consume(&Kind::Comma) {
                                break;
                            }
                        }
                    }
                    self.expect(&Kind::RParen, "expected `)` after arguments")?;
                    ExpressionKind::Call {
                        name: qualified_name,
                        arguments,
                    }
                } else {
                    if qualified_name.contains('.') {
                        return Err(self.error(
                            "E0108",
                            "a package name must be followed by a function call",
                            Some("write `package.function(...)`"),
                        ));
                    }
                    ExpressionKind::Name(qualified_name)
                }
            }
            Kind::LParen => {
                self.advance();
                let expression = self.expression(0)?;
                self.expect(&Kind::RParen, "expected `)`")?;
                return Ok(expression);
            }
            _ => {
                return Err(self.error(
                    "E0104",
                    "expected an expression",
                    Some("use a literal, variable, or function call"),
                ));
            }
        };
        Ok(Expression {
            kind,
            span: token.span,
        })
    }

    fn parse_hole_expression(
        &mut self,
        source: &str,
        span: crate::lexer::Span,
    ) -> Result<Expression, Diagnostic> {
        let tokens =
            crate::lexer::lex_with_source_id(source.trim(), span.source_id).map_err(|mut d| {
                d.span = span;
                d
            })?;
        let mut sub = Parser { tokens, cursor: 0 };
        let expression = sub.expression(0).map_err(|mut d| {
            d.span = span;
            d
        })?;
        sub.skip_newlines();
        if !sub.at(&Kind::Eof) {
            return Err(Diagnostic {
                code: "E0104",
                message: "expected a single expression in interpolation hole".to_owned(),
                span,
                help: None,
            });
        }
        Ok(expression)
    }

    fn binary_operator(&self) -> Option<(BinaryOp, u8)> {
        Some(match self.current().kind {
            Kind::Or => (BinaryOp::Or, 1),
            Kind::And => (BinaryOp::And, 2),
            Kind::EqualEqual => (BinaryOp::Equal, 3),
            Kind::BangEqual => (BinaryOp::NotEqual, 3),
            Kind::Less => (BinaryOp::Less, 4),
            Kind::LessEqual => (BinaryOp::LessEqual, 4),
            Kind::Greater => (BinaryOp::Greater, 4),
            Kind::GreaterEqual => (BinaryOp::GreaterEqual, 4),
            Kind::In => (BinaryOp::In, 4),
            Kind::Pipe => (BinaryOp::BitOr, 5),
            Kind::Caret => (BinaryOp::BitXor, 6),
            Kind::Amp => (BinaryOp::BitAnd, 7),
            Kind::ShiftLeft => (BinaryOp::ShiftLeft, 8),
            Kind::ShiftRight => (BinaryOp::ShiftRight, 8),
            Kind::Plus => (BinaryOp::Add, 9),
            Kind::Minus => (BinaryOp::Subtract, 9),
            Kind::Star => (BinaryOp::Multiply, 10),
            Kind::Slash => (BinaryOp::Divide, 10),
            Kind::Percent => (BinaryOp::Remainder, 10),
            _ => return None,
        })
    }

    fn take_name(&mut self, message: &str) -> Result<String, Diagnostic> {
        if let Kind::Name(name) = self.current().kind.clone() {
            self.advance();
            Ok(name)
        } else {
            Err(self.error("E0105", message, None))
        }
    }
    fn expect(&mut self, kind: &Kind, message: &str) -> Result<Token, Diagnostic> {
        if self.at(kind) {
            Ok(self.advance().clone())
        } else {
            Err(self.error("E0106", message, None))
        }
    }
    fn consume(&mut self, kind: &Kind) -> bool {
        if self.at(kind) {
            self.advance();
            true
        } else {
            false
        }
    }
    fn at(&self, kind: &Kind) -> bool {
        std::mem::discriminant(&self.current().kind) == std::mem::discriminant(kind)
    }
    fn current(&self) -> &Token {
        self.tokens
            .get(self.cursor)
            .unwrap_or_else(|| self.tokens.last().expect("lexer always emits EOF"))
    }
    fn advance(&mut self) -> &Token {
        let index = self.cursor;
        if !self.at(&Kind::Eof) {
            self.cursor += 1;
        }
        &self.tokens[index]
    }
    fn skip_newlines(&mut self) {
        while self.consume(&Kind::Newline) {}
    }
    fn skip_docs(&mut self) {
        while matches!(self.current().kind, Kind::DocComment(_)) {
            self.advance();
        }
    }
    fn error(&self, code: &'static str, message: &str, help: Option<&str>) -> Diagnostic {
        Diagnostic {
            code,
            message: message.to_owned(),
            span: self.current().span,
            help: help.map(str::to_owned),
        }
    }
}
