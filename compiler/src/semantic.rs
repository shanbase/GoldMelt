use std::collections::HashMap;

use crate::{ast::*, diagnostics::Diagnostic};

pub fn check(program: &Program) -> Result<(), Diagnostic> {
    let mut functions = HashMap::new();
    for function in &program.functions {
        if functions.insert(function.name.as_str(), function).is_some() {
            return Err(error(
                "E0200",
                format!("function `{}` is defined more than once", function.name),
                function.span,
                None,
            ));
        }
    }
    let Some(main) = functions.get("main") else {
        return Err(error(
            "E0201",
            "missing `main` function",
            program.functions[0].span,
            Some("declare `fn main():` as the program entry point"),
        ));
    };
    if !main.parameters.is_empty() || main.return_type != Type::Unit {
        return Err(error(
            "E0202",
            "`main` must take no arguments and return unit",
            main.span,
            None,
        ));
    }
    for function in &program.functions {
        let mut names = HashMap::new();
        for parameter in &function.parameters {
            if names.insert(parameter.name.clone(), parameter.ty).is_some() {
                return Err(error(
                    "E0203",
                    format!("duplicate parameter `{}`", parameter.name),
                    parameter.span,
                    None,
                ));
            }
        }
        let terminates = check_block(&function.body, function, &functions, &mut names)?;
        if function.return_type != Type::Unit && !terminates {
            return Err(error(
                "E0204",
                format!(
                    "function `{}` may finish without returning `{}`",
                    function.name,
                    function.return_type.source_name()
                ),
                function.span,
                Some("add a return statement to every control path"),
            ));
        }
    }
    Ok(())
}

fn check_block(
    block: &[Statement],
    function: &Function,
    functions: &HashMap<&str, &Function>,
    names: &mut HashMap<String, Type>,
) -> Result<bool, Diagnostic> {
    let mut terminates = false;
    for statement in block {
        if terminates {
            return Err(error(
                "E0205",
                "unreachable statement",
                statement.span,
                None,
            ));
        }
        match &statement.kind {
            StatementKind::Let {
                name,
                annotation,
                value,
            } => {
                if names.contains_key(name) {
                    return Err(error(
                        "E0206",
                        format!("`{name}` is already defined in this scope"),
                        statement.span,
                        None,
                    ));
                }
                let found = expression_type(value, names, functions)?;
                let ty = annotation.unwrap_or(found);
                expect_type(ty, found, value.span)?;
                if ty == Type::Unit {
                    return Err(error(
                        "E0216",
                        "a unit value cannot be stored in a variable",
                        statement.span,
                        None,
                    ));
                }
                names.insert(name.clone(), ty);
            }
            StatementKind::Assign { name, value } => {
                let expected = names.get(name).copied().ok_or_else(|| {
                    error(
                        "E0215",
                        format!("unknown variable `{name}`"),
                        statement.span,
                        Some("declare it with `let` or a type annotation first"),
                    )
                })?;
                expect_type(
                    expected,
                    expression_type(value, names, functions)?,
                    value.span,
                )?;
            }
            StatementKind::IndexAssign {
                array,
                index,
                value,
            } => {
                let array_type = expression_type(array, names, functions)?;
                let element_type = array_type.array_element().ok_or_else(|| {
                    error(
                        "E0218",
                        "index assignment requires an array",
                        array.span,
                        None,
                    )
                })?;
                expect_type(
                    Type::I64,
                    expression_type(index, names, functions)?,
                    index.span,
                )?;
                expect_type(
                    element_type,
                    expression_type(value, names, functions)?,
                    value.span,
                )?;
            }
            StatementKind::Return(value) => {
                match (function.return_type, value) {
                    (Type::Unit, None) => {}
                    (Type::Unit, Some(expr)) => {
                        return Err(error(
                            "E0207",
                            "unit function cannot return a value",
                            expr.span,
                            None,
                        ));
                    }
                    (expected, Some(expr)) => expect_type(
                        expected,
                        expression_type(expr, names, functions)?,
                        expr.span,
                    )?,
                    (_, None) => {
                        return Err(error(
                            "E0208",
                            "return value is required",
                            statement.span,
                            None,
                        ));
                    }
                }
                terminates = true;
            }
            StatementKind::Print(expr) => {
                expression_type(expr, names, functions)?;
            }
            StatementKind::Expr(expr) => {
                expression_type(expr, names, functions)?;
            }
            StatementKind::If {
                condition,
                then_body,
                else_body,
            } => {
                expect_type(
                    Type::Bool,
                    expression_type(condition, names, functions)?,
                    condition.span,
                )?;
                let then_terminates =
                    check_block(then_body, function, functions, &mut names.clone())?;
                let else_terminates = !else_body.is_empty()
                    && check_block(else_body, function, functions, &mut names.clone())?;
                terminates = then_terminates && else_terminates;
            }
            StatementKind::While { condition, body } => {
                expect_type(
                    Type::Bool,
                    expression_type(condition, names, functions)?,
                    condition.span,
                )?;
                check_block(body, function, functions, &mut names.clone())?;
            }
            StatementKind::ForRange {
                variable,
                start,
                end,
                body,
            } => {
                expect_type(
                    Type::I64,
                    expression_type(start, names, functions)?,
                    start.span,
                )?;
                expect_type(Type::I64, expression_type(end, names, functions)?, end.span)?;
                if names.contains_key(variable) {
                    return Err(error(
                        "E0217",
                        format!("`{variable}` is already defined in this scope"),
                        statement.span,
                        Some("choose a different loop variable"),
                    ));
                }
                let mut loop_names = names.clone();
                loop_names.insert(variable.clone(), Type::I64);
                check_block(body, function, functions, &mut loop_names)?;
            }
        }
    }
    Ok(terminates)
}

fn expression_type(
    expression: &Expression,
    names: &HashMap<String, Type>,
    functions: &HashMap<&str, &Function>,
) -> Result<Type, Diagnostic> {
    match &expression.kind {
        ExpressionKind::Integer(_) => Ok(Type::I64),
        ExpressionKind::Float(_) => Ok(Type::F64),
        ExpressionKind::Bool(_) => Ok(Type::Bool),
        ExpressionKind::String(_) => Ok(Type::Str),
        ExpressionKind::Array(elements) => {
            let Some(first) = elements.first() else {
                return Err(error(
                    "E0219",
                    "cannot infer the type of an empty array",
                    expression.span,
                    Some("add at least one element; empty array literals are not supported yet"),
                ));
            };
            let element_type = expression_type(first, names, functions)?;
            let array_type = Type::array_of(element_type).ok_or_else(|| {
                error(
                    "E0220",
                    format!(
                        "arrays of `{}` are not supported",
                        element_type.source_name()
                    ),
                    first.span,
                    None,
                )
            })?;
            for element in &elements[1..] {
                expect_type(
                    element_type,
                    expression_type(element, names, functions)?,
                    element.span,
                )?;
            }
            Ok(array_type)
        }
        ExpressionKind::Name(name) => names.get(name).copied().ok_or_else(|| {
            error(
                "E0209",
                format!("unknown variable `{name}`"),
                expression.span,
                None,
            )
        }),
        ExpressionKind::Unary { op, value } => {
            let ty = expression_type(value, names, functions)?;
            match op {
                UnaryOp::Negate if matches!(ty, Type::I64 | Type::F64) => Ok(ty),
                UnaryOp::Not if ty == Type::Bool => Ok(Type::Bool),
                _ => Err(error(
                    "E0210",
                    format!("operator is not defined for `{}`", ty.source_name()),
                    expression.span,
                    None,
                )),
            }
        }
        ExpressionKind::Binary { left, op, right } => {
            let a = expression_type(left, names, functions)?;
            let b = expression_type(right, names, functions)?;
            let same = a == b;
            match op {
                BinaryOp::Add
                | BinaryOp::Subtract
                | BinaryOp::Multiply
                | BinaryOp::Divide
                | BinaryOp::Remainder
                    if same && matches!(a, Type::I64 | Type::F64) =>
                {
                    Ok(a)
                }
                BinaryOp::Add if a == Type::Str && b == Type::Str => Ok(Type::Str),
                BinaryOp::Equal | BinaryOp::NotEqual
                    if same && matches!(a, Type::I64 | Type::F64 | Type::Bool | Type::Str) =>
                {
                    Ok(Type::Bool)
                }
                BinaryOp::Less
                | BinaryOp::LessEqual
                | BinaryOp::Greater
                | BinaryOp::GreaterEqual
                    if same && matches!(a, Type::I64 | Type::F64) =>
                {
                    Ok(Type::Bool)
                }
                BinaryOp::And | BinaryOp::Or if a == Type::Bool && b == Type::Bool => {
                    Ok(Type::Bool)
                }
                _ => Err(error(
                    "E0211",
                    format!(
                        "incompatible operands `{}` and `{}`",
                        a.source_name(),
                        b.source_name()
                    ),
                    expression.span,
                    None,
                )),
            }
        }
        ExpressionKind::Index { array, index } => {
            let array_type = expression_type(array, names, functions)?;
            let element_type = array_type
                .array_element()
                .ok_or_else(|| error("E0221", "indexing requires an array", array.span, None))?;
            expect_type(
                Type::I64,
                expression_type(index, names, functions)?,
                index.span,
            )?;
            Ok(element_type)
        }
        ExpressionKind::Call { name, arguments } => {
            if name == "__gold_time_seconds" {
                if !arguments.is_empty() {
                    return Err(error(
                        "E0227",
                        "`__gold_time_seconds` expects no arguments",
                        expression.span,
                        None,
                    ));
                }
                return Ok(Type::F64);
            }
            if name == "__gold_window_show" {
                if arguments.len() != 3 {
                    return Err(error(
                        "E0226",
                        format!("`{name}` expects 3 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                for argument in &arguments[..2] {
                    expect_type(
                        Type::Str,
                        expression_type(argument, names, functions)?,
                        argument.span,
                    )?;
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[2], names, functions)?,
                    arguments[2].span,
                )?;
                return Ok(Type::Unit);
            }
            if name == "__gold_window_ask_yes_no" {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!("`{name}` expects 2 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                for argument in arguments {
                    expect_type(
                        Type::Str,
                        expression_type(argument, names, functions)?,
                        argument.span,
                    )?;
                }
                return Ok(Type::Bool);
            }
            if name == "assert" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0225",
                        format!("`assert` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::Bool,
                    expression_type(&arguments[0], names, functions)?,
                    arguments[0].span,
                )?;
                return Ok(Type::Unit);
            }
            if name == "to_f64" || name == "to_i64" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0224",
                        format!("`{name}` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let argument_type = expression_type(&arguments[0], names, functions)?;
                let expected = if name == "to_f64" {
                    Type::I64
                } else {
                    Type::F64
                };
                expect_type(expected, argument_type, arguments[0].span)?;
                return Ok(if name == "to_f64" {
                    Type::F64
                } else {
                    Type::I64
                });
            }
            if name == "len" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0222",
                        format!("`len` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let ty = expression_type(&arguments[0], names, functions)?;
                if ty.array_element().is_some() {
                    return Ok(Type::I64);
                }
                return Err(error(
                    "E0223",
                    "`len` expects an array",
                    arguments[0].span,
                    None,
                ));
            }
            let function = functions.get(name.as_str()).ok_or_else(|| {
                error(
                    "E0212",
                    format!("unknown function `{name}`"),
                    expression.span,
                    None,
                )
            })?;
            if function.parameters.len() != arguments.len() {
                return Err(error(
                    "E0213",
                    format!(
                        "function `{name}` expects {} arguments, found {}",
                        function.parameters.len(),
                        arguments.len()
                    ),
                    expression.span,
                    None,
                ));
            }
            for (argument, parameter) in arguments.iter().zip(&function.parameters) {
                expect_type(
                    parameter.ty,
                    expression_type(argument, names, functions)?,
                    argument.span,
                )?;
            }
            Ok(function.return_type)
        }
    }
}

fn expect_type(expected: Type, found: Type, span: crate::lexer::Span) -> Result<(), Diagnostic> {
    if expected == found {
        Ok(())
    } else {
        Err(error(
            "E0214",
            format!(
                "type mismatch: expected `{}`, found `{}`",
                expected.source_name(),
                found.source_name()
            ),
            span,
            Some("use a value with the declared type"),
        ))
    }
}

fn error(
    code: &'static str,
    message: impl Into<String>,
    span: crate::lexer::Span,
    help: Option<&str>,
) -> Diagnostic {
    Diagnostic {
        code,
        message: message.into(),
        span,
        help: help.map(str::to_owned),
    }
}
