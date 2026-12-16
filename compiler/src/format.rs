//! Source formatter for Gold (`melt fmt`): parses to the AST and
//! prints a canonical layout (4-space indent, one statement per
//! line, expression parentheses only where precedence needs them).
//!
//! `#` comments are not preserved (the lexer discards them), so a
//! file containing any outside a string literal is refused with
//! E0600 instead of silently losing them. Doc comments (`///`) are
//! preserved. Compound assignments print in expanded form.

use crate::ast::*;
use crate::diagnostics::Diagnostic;
use crate::lexer::Span;

pub fn format_source(source: &str) -> Result<String, Diagnostic> {
    if contains_comment(source) {
        return Err(Diagnostic {
            code: "E0600",
            message: "melt fmt does not preserve `#` comments yet".to_owned(),
            span: Span {
                source_id: 0,
                line: 1,
                column: 1,
            },
            help: Some("remove the comments or skip formatting this file".to_owned()),
        });
    }
    let tokens = crate::lexer::lex_with_source_id(source, 0)?;
    let program = crate::parser::parse(tokens)?;
    Ok(format_program(&program))
}

fn contains_comment(source: &str) -> bool {
    let mut in_string = false;
    let mut chars = source.chars().peekable();
    while let Some(c) = chars.next() {
        if in_string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                in_string = false;
            }
        } else if c == '"' {
            in_string = true;
        } else if c == '#' {
            return true;
        }
    }
    false
}

pub fn format_program(program: &Program) -> String {
    let mut out = String::new();
    for import in &program.imports {
        out.push_str(&format!("import {}", import.name));
        let last = import.name.rsplit('.').next().unwrap_or(&import.name);
        if import.alias != last {
            out.push_str(&format!(" as {}", import.alias));
        }
        out.push('\n');
    }
    if !program.imports.is_empty() && !program.functions.is_empty() {
        out.push('\n');
    }
    for (index, function) in program.functions.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        if let Some(doc) = &function.doc {
            for line in doc.lines() {
                out.push_str("/// ");
                out.push_str(line);
                out.push('\n');
            }
        }
        let params: Vec<String> = function
            .parameters
            .iter()
            .map(|param| format!("{}: {}", param.name, param.ty.source_name()))
            .collect();
        out.push_str(&format!(
            "def {}({}) -> {}:\n",
            function.name,
            params.join(", "),
            function.return_type.source_name()
        ));
        format_block(&function.body, 1, &mut out);
    }
    out
}

fn line(out: &mut String, indent: usize, text: &str) {
    for _ in 0..indent {
        out.push_str("    ");
    }
    out.push_str(text);
    out.push('\n');
}

fn format_block(stmts: &[Statement], indent: usize, out: &mut String) {
    for stmt in stmts {
        format_stmt(stmt, indent, out);
    }
}

fn format_stmt(stmt: &Statement, indent: usize, out: &mut String) {
    match &stmt.kind {
        StatementKind::Let {
            name,
            annotation,
            value,
        } => {
            let ann = match annotation {
                Some(ty) => format!(": {}", ty.source_name()),
                None => String::new(),
            };
            line(
                out,
                indent,
                &format!("let {name}{ann} = {}", expr(value, 0)),
            );
        }
        StatementKind::Assign { name, value } => {
            line(out, indent, &format!("{name} = {}", expr(value, 0)));
        }
        StatementKind::IndexAssign {
            array,
            index,
            value,
        } => {
            line(
                out,
                indent,
                &format!(
                    "{}[{}] = {}",
                    expr(array, 12),
                    expr(index, 0),
                    expr(value, 0)
                ),
            );
        }
        StatementKind::Return(Some(value)) => {
            line(out, indent, &format!("return {}", expr(value, 0)));
        }
        StatementKind::Return(None) => line(out, indent, "return"),
        StatementKind::Print(args) => {
            let inner: Vec<String> = args.iter().map(|a| expr(a, 0)).collect();
            line(out, indent, &format!("print({})", inner.join(", ")));
        }
        StatementKind::If {
            condition,
            then_body,
            else_body,
        } => format_if(condition, then_body, else_body, indent, out, "if"),
        StatementKind::While { condition, body } => {
            line(out, indent, &format!("while {}:", expr(condition, 0)));
            format_block(body, indent + 1, out);
        }
        StatementKind::ForRange {
            variable,
            start,
            end,
            inclusive,
            body,
        } => {
            let op = if *inclusive { "..=" } else { ".." };
            line(
                out,
                indent,
                &format!("for {variable} in {}{op}{}:", expr(start, 0), expr(end, 0)),
            );
            format_block(body, indent + 1, out);
        }
        StatementKind::ForEach {
            variable,
            iterable,
            body,
        } => {
            line(
                out,
                indent,
                &format!("for {variable} in {}:", expr(iterable, 0)),
            );
            format_block(body, indent + 1, out);
        }
        StatementKind::Break => line(out, indent, "break"),
        StatementKind::Continue => line(out, indent, "continue"),
        StatementKind::Expr(value) => line(out, indent, &expr(value, 0)),
    }
}

fn format_if(
    condition: &Expression,
    then_body: &[Statement],
    else_body: &[Statement],
    indent: usize,
    out: &mut String,
    keyword: &str,
) {
    line(out, indent, &format!("{keyword} {}:", expr(condition, 0)));
    format_block(then_body, indent + 1, out);
    if else_body.len() == 1
        && let StatementKind::If {
            condition: nested_condition,
            then_body: nested_then,
            else_body: nested_else,
        } = &else_body[0].kind
    {
        format_if(
            nested_condition,
            nested_then,
            nested_else,
            indent,
            out,
            "elif",
        );
        return;
    }
    if !else_body.is_empty() {
        line(out, indent, "else:");
        format_block(else_body, indent + 1, out);
    }
}

fn op_prec(op: BinaryOp) -> i64 {
    match op {
        BinaryOp::Or => 1,
        BinaryOp::And => 2,
        BinaryOp::Equal | BinaryOp::NotEqual => 3,
        BinaryOp::Less
        | BinaryOp::LessEqual
        | BinaryOp::Greater
        | BinaryOp::GreaterEqual
        | BinaryOp::In => 4,
        BinaryOp::BitOr => 5,
        BinaryOp::BitXor => 6,
        BinaryOp::BitAnd => 7,
        BinaryOp::ShiftLeft | BinaryOp::ShiftRight => 8,
        BinaryOp::Add | BinaryOp::Subtract => 9,
        BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Remainder => 10,
    }
}

fn op_text(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::In => "in",
        BinaryOp::And => "and",
        BinaryOp::Or => "or",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitOr => "|",
        BinaryOp::BitXor => "^",
        BinaryOp::ShiftLeft => "<<",
        BinaryOp::ShiftRight => ">>",
    }
}

fn escape_literal(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '{' => out.push_str("{{"),
            _ => out.push(ch),
        }
    }
    out
}

fn float_text(value: f64) -> String {
    let text = format!("{value}");
    if text.contains('.') || text.contains('e') || text.contains("inf") || text.contains("NaN") {
        text
    } else {
        format!("{text}.0")
    }
}

fn interp_pieces(expression: &Expression) -> Option<Vec<String>> {
    fn collect(expression: &Expression, out: &mut Vec<String>, calls: &mut usize) -> bool {
        match &expression.kind {
            ExpressionKind::String(value) => {
                out.push(escape_literal(value));
                true
            }
            ExpressionKind::Call { name, arguments }
                if name == "__gold_interp_str" && arguments.len() == 1 =>
            {
                *calls += 1;
                out.push(format!("{{{}}}", expr(&arguments[0], 0)));
                true
            }
            ExpressionKind::Binary {
                left,
                op: BinaryOp::Add,
                right,
            } => collect(left, out, calls) && collect(right, out, calls),
            _ => false,
        }
    }
    let mut out = Vec::new();
    let mut calls = 0;
    if collect(expression, &mut out, &mut calls) && calls > 0 {
        Some(out)
    } else {
        None
    }
}

fn expr(expression: &Expression, min_prec: i64) -> String {
    if let Some(pieces) = interp_pieces(expression) {
        return format!("\"{}\"", pieces.join(""));
    }
    let (text, prec): (String, i64) = match &expression.kind {
        ExpressionKind::Integer(value) => (value.to_string(), 12),
        ExpressionKind::Float(value) => (float_text(*value), 12),
        ExpressionKind::Bool(value) => (value.to_string(), 12),
        ExpressionKind::String(value) => (format!("\"{}\"", escape_literal(value)), 12),
        ExpressionKind::Array(elements) => {
            let inner: Vec<String> = elements.iter().map(|e| expr(e, 0)).collect();
            (format!("[{}]", inner.join(", ")), 12)
        }
        ExpressionKind::Map(entries) => {
            let inner: Vec<String> = entries
                .iter()
                .map(|(k, v)| format!("{}: {}", expr(k, 0), expr(v, 0)))
                .collect();
            (format!("{{{}}}", inner.join(", ")), 12)
        }
        ExpressionKind::Name(name) => (name.clone(), 12),
        ExpressionKind::Index { array, index } => {
            (format!("{}[{}]", expr(array, 12), expr(index, 0)), 12)
        }
        ExpressionKind::Unary { op, value } => {
            let inner = expr(value, 11);
            let text = match op {
                UnaryOp::Negate => format!("-{inner}"),
                UnaryOp::Not => format!("not {inner}"),
                UnaryOp::BitNot => format!("~{inner}"),
            };
            (text, 11)
        }
        ExpressionKind::Binary { left, op, right } => {
            let prec = op_prec(*op);
            (
                format!(
                    "{} {} {}",
                    expr(left, prec),
                    op_text(*op),
                    expr(right, prec + 1)
                ),
                prec,
            )
        }
        ExpressionKind::Call { name, arguments } => {
            let inner: Vec<String> = arguments.iter().map(|a| expr(a, 0)).collect();
            (format!("{name}({})", inner.join(", ")), 12)
        }
    };
    if prec < min_prec {
        format!("({text})")
    } else {
        text
    }
}
