use std::collections::{HashMap, HashSet};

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
            Some("declare `def main():` as the program entry point"),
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
        if function.native {
            // Native declarations carry their signature from the package
            // manifest; there is no body to check.
            continue;
        }
        if function.name.starts_with("__gold") {
            return Err(error(
                "E0229",
                format!("function name `{}` is reserved", function.name),
                function.span,
                Some("names starting with `__gold` are reserved for the Melt runtime"),
            ));
        }
        if matches!(
            function.name.as_str(),
            "len"
                | "assert"
                | "to_f64"
                | "to_i64"
                | "clone"
                | "new_i64"
                | "new_f64"
                | "new_bool"
                | "new_str"
                | "substr"
                | "split_str"
                | "join_str"
                | "read_file"
                | "write_file"
                | "append_file"
                | "chr"
                | "to_str"
                | "rand_f64"
                | "rand_i64"
                | "rand_seed"
                | "write_f64s"
                | "read_f64s"
                | "input"
                | "arg_count"
                | "arg_at"
                | "exit"
                | "push_i64"
                | "push_f64"
                | "push_bool"
                | "push_str"
                | "pop_i64"
                | "pop_f64"
                | "pop_bool"
                | "pop_str"
                | "map_new_i64"
                | "map_new_f64"
                | "map_new_bool"
                | "map_new_str"
                | "map_has_i64"
                | "map_has_f64"
                | "map_has_bool"
                | "map_has_str"
                | "map_get_i64"
                | "map_get_f64"
                | "map_get_bool"
                | "map_get_str"
                | "map_set_i64"
                | "map_set_f64"
                | "map_set_bool"
                | "map_set_str"
                | "map_keys_i64"
                | "map_keys_f64"
                | "map_keys_bool"
                | "map_keys_str"
        ) || math_builtin(&function.name).is_some()
        {
            return Err(error(
                "E0234",
                format!("function name `{}` conflicts with a builtin", function.name),
                function.span,
                Some("choose a different name; builtins cannot be redefined"),
            ));
        }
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
        // Managed parameters are non-owning borrows: the caller keeps
        // ownership, so the callee must clone before moving them.
        let borrowed: HashSet<String> = function
            .parameters
            .iter()
            .filter(|parameter| managed(parameter.ty))
            .map(|parameter| parameter.name.clone())
            .collect();
        let mut moved = HashSet::new();
        let terminates = check_block(
            &function.body,
            function,
            &functions,
            &mut names,
            false,
            &mut moved,
            &borrowed,
        )?;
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
    in_loop: bool,
    moved: &mut HashSet<String>,
    borrowed: &HashSet<String>,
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
                let found = expression_type(value, names, functions, moved, borrowed, true)?;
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
                moved.remove(name);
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
                if borrowed.contains(name) && managed(expected) {
                    return Err(error(
                        "E0233",
                        format!("cannot assign to borrowed parameter `{name}`"),
                        statement.span,
                        Some("declare a local variable and assign to that instead"),
                    ));
                }
                expect_type(
                    expected,
                    expression_type(value, names, functions, moved, borrowed, true)?,
                    value.span,
                )?;
                moved.remove(name);
            }
            StatementKind::IndexAssign {
                array,
                index,
                value,
            } => {
                let array_type = expression_type(array, names, functions, moved, borrowed, false)?;
                if let Some(value_type) = array_type.map_value() {
                    expect_type(
                        Type::Str,
                        expression_type(index, names, functions, moved, borrowed, false)?,
                        index.span,
                    )?;
                    expect_type(
                        value_type,
                        expression_type(value, names, functions, moved, borrowed, true)?,
                        value.span,
                    )?;
                } else {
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
                        expression_type(index, names, functions, moved, borrowed, false)?,
                        index.span,
                    )?;
                    expect_type(
                        element_type,
                        expression_type(value, names, functions, moved, borrowed, true)?,
                        value.span,
                    )?;
                }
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
                        expression_type(expr, names, functions, moved, borrowed, true)?,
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
            StatementKind::Print(arguments) => {
                for argument in arguments {
                    let ty = expression_type(argument, names, functions, moved, borrowed, false)?;
                    match ty {
                        Type::ArrayI64 | Type::ArrayF64 | Type::ArrayBool | Type::ArrayStr => {
                            return Err(error(
                                "E0308",
                                "cannot print an array value directly",
                                argument.span,
                                None,
                            ));
                        }
                        Type::Unit => {
                            return Err(error(
                                "E0301",
                                "cannot print a unit value",
                                argument.span,
                                None,
                            ));
                        }
                        _ => {}
                    }
                }
            }
            StatementKind::Expr(expr) => {
                expression_type(expr, names, functions, moved, borrowed, false)?;
            }
            StatementKind::If {
                condition,
                then_body,
                else_body,
            } => {
                expect_type(
                    Type::Bool,
                    expression_type(condition, names, functions, moved, borrowed, false)?,
                    condition.span,
                )?;
                let mut then_names = names.clone();
                let mut then_moved = moved.clone();
                let then_terminates = check_block(
                    then_body,
                    function,
                    functions,
                    &mut then_names,
                    in_loop,
                    &mut then_moved,
                    borrowed,
                )?;
                let mut else_names = names.clone();
                let mut else_moved = moved.clone();
                let else_terminates = !else_body.is_empty()
                    && check_block(
                        else_body,
                        function,
                        functions,
                        &mut else_names,
                        in_loop,
                        &mut else_moved,
                        borrowed,
                    )?;
                // A variable moved on either path may be moved afterwards.
                moved.extend(then_moved);
                moved.extend(else_moved);
                terminates = then_terminates && else_terminates;
            }
            StatementKind::While { condition, body } => {
                expect_type(
                    Type::Bool,
                    expression_type(condition, names, functions, moved, borrowed, false)?,
                    condition.span,
                )?;
                check_loop_body(body, function, functions, names, moved, borrowed)?;
            }
            StatementKind::ForRange {
                variable,
                start,
                end,
                inclusive: _,
                body,
            } => {
                expect_type(
                    Type::I64,
                    expression_type(start, names, functions, moved, borrowed, false)?,
                    start.span,
                )?;
                expect_type(
                    Type::I64,
                    expression_type(end, names, functions, moved, borrowed, false)?,
                    end.span,
                )?;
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
                check_loop_body(body, function, functions, &loop_names, moved, borrowed)?;
            }
            StatementKind::ForEach {
                variable,
                iterable,
                body,
            } => {
                let iterable_ty =
                    expression_type(iterable, names, functions, moved, borrowed, false)?;
                let element_ty = match iterable_ty.array_element() {
                    Some(element) => element,
                    None if iterable_ty == Type::Str => Type::I64,
                    None if iterable_ty.map_value().is_some() => Type::Str,
                    None => {
                        return Err(error(
                            "E0238",
                            format!(
                                "`for` expects an array, str, or map to iterate, found `{}`",
                                iterable_ty.source_name()
                            ),
                            iterable.span,
                            Some(
                                "iterate over a range like `for i in 0..10:` or a collection like `for x in xs:`",
                            ),
                        ));
                    }
                };
                if names.contains_key(variable) {
                    return Err(error(
                        "E0217",
                        format!("`{variable}` is already defined in this scope"),
                        statement.span,
                        Some("choose a different loop variable"),
                    ));
                }
                let mut loop_names = names.clone();
                loop_names.insert(variable.clone(), element_ty);
                check_loop_body(body, function, functions, &loop_names, moved, borrowed)?;
            }
            StatementKind::Break | StatementKind::Continue => {
                if !in_loop {
                    let keyword = if matches!(statement.kind, StatementKind::Break) {
                        "break"
                    } else {
                        "continue"
                    };
                    return Err(error(
                        "E0228",
                        format!("`{keyword}` is only valid inside a loop"),
                        statement.span,
                        Some("place it inside a `while` or `for` loop body"),
                    ));
                }
                terminates = true;
            }
        }
    }
    Ok(terminates)
}

/// Check a loop body, accounting for moves carried across iterations: a
/// variable moved during the body is treated as moved at the start of the
/// next iteration, so the body is re-checked with those moves pre-seeded.
fn check_loop_body(
    body: &[Statement],
    function: &Function,
    functions: &HashMap<&str, &Function>,
    names: &HashMap<String, Type>,
    moved: &mut HashSet<String>,
    borrowed: &HashSet<String>,
) -> Result<(), Diagnostic> {
    let mut body_names = names.clone();
    let mut body_moved = moved.clone();
    check_block(
        body,
        function,
        functions,
        &mut body_names,
        true,
        &mut body_moved,
        borrowed,
    )?;
    let carried: Vec<String> = body_moved.difference(moved).cloned().collect();
    if carried.is_empty() {
        return Ok(());
    }
    let mut reseeded = moved.clone();
    reseeded.extend(carried);
    let mut reseeded_names = names.clone();
    check_block(
        body,
        function,
        functions,
        &mut reseeded_names,
        true,
        &mut reseeded,
        borrowed,
    )?;
    Ok(())
}

/// `consume` marks value positions that take ownership of a managed value
/// (let/assign/return/call arguments/array elements). Borrow positions leave
/// the source variable live.
fn expression_type(
    expression: &Expression,
    names: &HashMap<String, Type>,
    functions: &HashMap<&str, &Function>,
    moved: &mut HashSet<String>,
    borrowed: &HashSet<String>,
    consume: bool,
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
            let element_type = expression_type(first, names, functions, moved, borrowed, true)?;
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
                    expression_type(element, names, functions, moved, borrowed, true)?,
                    element.span,
                )?;
            }
            Ok(array_type)
        }
        ExpressionKind::Map(entries) => {
            let Some((_, first_value)) = entries.first() else {
                return Err(error(
                    "E0241",
                    "cannot infer the type of an empty map",
                    expression.span,
                    Some("add at least one entry, or start with map_new_i64()"),
                ));
            };
            for (key, _) in entries {
                expect_type(
                    Type::Str,
                    expression_type(key, names, functions, moved, borrowed, true)?,
                    key.span,
                )?;
            }
            let value_type = expression_type(first_value, names, functions, moved, borrowed, true)?;
            let map_type = Type::map_of(value_type).ok_or_else(|| {
                error(
                    "E0243",
                    format!("maps of `{}` are not supported", value_type.source_name()),
                    first_value.span,
                    None,
                )
            })?;
            for (_, value) in &entries[1..] {
                expect_type(
                    value_type,
                    expression_type(value, names, functions, moved, borrowed, true)?,
                    value.span,
                )?;
            }
            Ok(map_type)
        }
        ExpressionKind::Name(name) => {
            let ty = names.get(name).copied().ok_or_else(|| {
                error(
                    "E0209",
                    format!("unknown variable `{name}`"),
                    expression.span,
                    None,
                )
            })?;
            if moved.contains(name) {
                return Err(error(
                    "E0230",
                    format!("use of moved value `{name}`"),
                    expression.span,
                    Some(
                        "the value was moved earlier; use `clone(name)` to copy it or reassign it first",
                    ),
                ));
            }
            if consume && borrowed.contains(name) {
                return Err(error(
                    "E0232",
                    format!("cannot move borrowed parameter `{name}`"),
                    expression.span,
                    Some(
                        "parameters borrow the caller's value; use `clone(name)` to take ownership",
                    ),
                ));
            }
            if consume && managed(ty) {
                moved.insert(name.clone());
            }
            Ok(ty)
        }
        ExpressionKind::Unary { op, value } => {
            let ty = expression_type(value, names, functions, moved, borrowed, false)?;
            match op {
                UnaryOp::Negate if matches!(ty, Type::I64 | Type::F64) => Ok(ty),
                UnaryOp::Not if ty == Type::Bool => Ok(Type::Bool),
                UnaryOp::BitNot if ty == Type::I64 => Ok(Type::I64),
                UnaryOp::BitNot => Err(error(
                    "E0236",
                    format!("`~` expects an i64 operand, found `{}`", ty.source_name()),
                    expression.span,
                    None,
                )),
                _ => Err(error(
                    "E0210",
                    format!("operator is not defined for `{}`", ty.source_name()),
                    expression.span,
                    None,
                )),
            }
        }
        ExpressionKind::Binary { left, op, right } => {
            let a = expression_type(left, names, functions, moved, borrowed, false)?;
            let b = expression_type(right, names, functions, moved, borrowed, false)?;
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
                    if same && matches!(a, Type::I64 | Type::F64 | Type::Str) =>
                {
                    Ok(Type::Bool)
                }
                BinaryOp::Less
                | BinaryOp::LessEqual
                | BinaryOp::Greater
                | BinaryOp::GreaterEqual => Err(error(
                    "E0237",
                    format!(
                        "ordering comparisons expect two i64, two f64, or two str operands, found `{}` and `{}`",
                        a.source_name(),
                        b.source_name()
                    ),
                    expression.span,
                    None,
                )),
                BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::ShiftLeft
                | BinaryOp::ShiftRight
                    if a == Type::I64 && b == Type::I64 =>
                {
                    Ok(Type::I64)
                }
                BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::ShiftLeft
                | BinaryOp::ShiftRight => Err(error(
                    "E0236",
                    format!(
                        "bitwise and shift operators expect i64 operands, found `{}` and `{}`",
                        a.source_name(),
                        b.source_name()
                    ),
                    expression.span,
                    None,
                )),
                BinaryOp::Add if same && a.array_element().is_some() => Ok(a),
                BinaryOp::Equal | BinaryOp::NotEqual if a == b && a.array_element().is_some() => {
                    Ok(Type::Bool)
                }
                BinaryOp::In if a == b && a == Type::Str => Ok(Type::Bool),
                BinaryOp::In if Some(a) == b.array_element() => Ok(Type::Bool),
                BinaryOp::In => Err(error(
                    "E0240",
                    format!(
                        "`in` expects an element value and an array of that type, or two strings, found `{}` in `{}`",
                        a.source_name(),
                        b.source_name()
                    ),
                    expression.span,
                    None,
                )),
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
            let array_type = expression_type(array, names, functions, moved, borrowed, false)?;
            if let Some(value_type) = array_type.map_value() {
                expect_type(
                    Type::Str,
                    expression_type(index, names, functions, moved, borrowed, false)?,
                    index.span,
                )?;
                return Ok(value_type);
            }
            // Strings index bytes: s[i] yields the i64 value of one byte.
            let element_type = if array_type == Type::Str {
                Type::I64
            } else {
                array_type.array_element().ok_or_else(|| {
                    error(
                        "E0221",
                        "indexing requires an array or string",
                        array.span,
                        None,
                    )
                })?
            };
            expect_type(
                Type::I64,
                expression_type(index, names, functions, moved, borrowed, false)?,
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
                        expression_type(argument, names, functions, moved, borrowed, false)?,
                        argument.span,
                    )?;
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[2], names, functions, moved, borrowed, false)?,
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
                        expression_type(argument, names, functions, moved, borrowed, false)?,
                        argument.span,
                    )?;
                }
                return Ok(Type::Bool);
            }
            if let Some(intrinsic) = crate::intrinsics::lookup(name) {
                if arguments.len() != intrinsic.params.len() {
                    return Err(error(
                        "E0227",
                        format!(
                            "`{name}` expects {} argument(s), found {}",
                            intrinsic.params.len(),
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                for (argument, parameter) in arguments.iter().zip(intrinsic.params.iter()) {
                    expect_type(
                        crate::intrinsics::param_type(*parameter),
                        expression_type(argument, names, functions, moved, borrowed, false)?,
                        argument.span,
                    )?;
                }
                return Ok(crate::intrinsics::return_type(intrinsic.ret));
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
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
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
                let argument_type =
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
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
                let ty = expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
                if ty.array_element().is_some() || ty == Type::Str || ty.map_value().is_some() {
                    return Ok(Type::I64);
                }
                return Err(error(
                    "E0223",
                    "`len` expects an array, string, or map",
                    arguments[0].span,
                    None,
                ));
            }
            if let Some(array_type) = new_array_type(name) {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`{name}` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(array_type);
            }
            if name == "substr" {
                if arguments.len() != 3 {
                    return Err(error(
                        "E0227",
                        format!("`substr` expects 3 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::Str,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                expect_type(
                    Type::I64,
                    expression_type(&arguments[1], names, functions, moved, borrowed, false)?,
                    arguments[1].span,
                )?;
                expect_type(
                    Type::I64,
                    expression_type(&arguments[2], names, functions, moved, borrowed, false)?,
                    arguments[2].span,
                )?;
                return Ok(Type::Str);
            }
            if name == "split_str" {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!("`split_str` expects 2 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::Str,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                expect_type(
                    Type::Str,
                    expression_type(&arguments[1], names, functions, moved, borrowed, false)?,
                    arguments[1].span,
                )?;
                return Ok(Type::ArrayStr);
            }
            if name == "join_str" {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!("`join_str` expects 2 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::ArrayStr,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                expect_type(
                    Type::Str,
                    expression_type(&arguments[1], names, functions, moved, borrowed, false)?,
                    arguments[1].span,
                )?;
                return Ok(Type::Str);
            }
            if name == "arg_count" {
                if !arguments.is_empty() {
                    return Err(error(
                        "E0227",
                        format!("`arg_count` expects 0 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                return Ok(Type::I64);
            }
            if name == "arg_at" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`arg_at` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::Str);
            }
            if name == "exit" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`exit` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::Unit);
            }
            if name == "__gold_interp_str" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!(
                            "internal interpolation expects 1 argument, found {}",
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                let ty = expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
                if !matches!(ty, Type::Str | Type::I64 | Type::F64 | Type::Bool) {
                    return Err(error(
                        "E0239",
                        format!(
                            "cannot interpolate a `{}` value into a string",
                            ty.source_name()
                        ),
                        arguments[0].span,
                        Some("interpolate str, i64, f64, or bool values"),
                    ));
                }
                return Ok(Type::Str);
            }
            if matches!(
                name.as_str(),
                "push_i64" | "push_f64" | "push_bool" | "push_str"
            ) {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!("`{name}` expects 2 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let (arr_ty, elem_ty) = match name.as_str() {
                    "push_i64" => (Type::ArrayI64, Type::I64),
                    "push_f64" => (Type::ArrayF64, Type::F64),
                    "push_bool" => (Type::ArrayBool, Type::Bool),
                    _ => (Type::ArrayStr, Type::Str),
                };
                expect_type(
                    arr_ty,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                expect_type(
                    elem_ty,
                    expression_type(&arguments[1], names, functions, moved, borrowed, false)?,
                    arguments[1].span,
                )?;
                return Ok(arr_ty);
            }
            if matches!(
                name.as_str(),
                "pop_i64" | "pop_f64" | "pop_bool" | "pop_str"
            ) {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`{name}` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let arr_ty = match name.as_str() {
                    "pop_i64" => Type::ArrayI64,
                    "pop_f64" => Type::ArrayF64,
                    "pop_bool" => Type::ArrayBool,
                    _ => Type::ArrayStr,
                };
                expect_type(
                    arr_ty,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(arr_ty);
            }
            if matches!(
                name.as_str(),
                "map_new_i64" | "map_new_f64" | "map_new_bool" | "map_new_str"
            ) {
                if !arguments.is_empty() {
                    return Err(error(
                        "E0227",
                        format!("`{name}` expects 0 arguments, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let value_ty = match name.as_str() {
                    "map_new_i64" => Type::I64,
                    "map_new_f64" => Type::F64,
                    "map_new_bool" => Type::Bool,
                    _ => Type::Str,
                };
                return Ok(Type::map_of(value_ty).unwrap());
            }
            if matches!(
                name.as_str(),
                "map_has_i64"
                    | "map_has_f64"
                    | "map_has_bool"
                    | "map_has_str"
                    | "map_get_i64"
                    | "map_get_f64"
                    | "map_get_bool"
                    | "map_get_str"
                    | "map_set_i64"
                    | "map_set_f64"
                    | "map_set_bool"
                    | "map_set_str"
                    | "map_keys_i64"
                    | "map_keys_f64"
                    | "map_keys_bool"
                    | "map_keys_str"
            ) {
                let is_get = name.contains("_get_");
                let is_set = name.contains("_set_");
                let is_keys = name.contains("_keys_");
                let expected_args = if is_get || is_set {
                    3
                } else if is_keys {
                    1
                } else {
                    2
                };
                if arguments.len() != expected_args {
                    return Err(error(
                        "E0227",
                        format!(
                            "`{name}` expects {expected_args} arguments, found {}",
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                let value_ty = match name.as_str() {
                    n if n.ends_with("_i64") => Type::I64,
                    n if n.ends_with("_f64") => Type::F64,
                    n if n.ends_with("_bool") => Type::Bool,
                    _ => Type::Str,
                };
                let expected_map = Type::map_of(value_ty).unwrap();
                let map_arg_ty =
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
                if map_arg_ty != expected_map {
                    return Err(error(
                        "E0244",
                        format!(
                            "`{name}` expects a `{}` map, found `{}`",
                            expected_map.source_name(),
                            map_arg_ty.source_name()
                        ),
                        arguments[0].span,
                        None,
                    ));
                }
                if !is_keys {
                    expect_type(
                        Type::Str,
                        expression_type(&arguments[1], names, functions, moved, borrowed, false)?,
                        arguments[1].span,
                    )?;
                }
                if is_get || is_set {
                    expect_type(
                        value_ty,
                        expression_type(&arguments[2], names, functions, moved, borrowed, false)?,
                        arguments[2].span,
                    )?;
                }
                return Ok(if is_keys {
                    Type::ArrayStr
                } else if is_get {
                    value_ty
                } else {
                    Type::Bool
                });
            }
            if name == "read_file" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`read_file` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::Str,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::Str);
            }
            if name == "write_file" {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!(
                            "`write_file` expects 2 arguments, found {}",
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                for argument in arguments {
                    expect_type(
                        Type::Str,
                        expression_type(argument, names, functions, moved, borrowed, false)?,
                        argument.span,
                    )?;
                }
                return Ok(Type::Bool);
            }
            if name == "append_file" {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!(
                            "`append_file` expects 2 arguments, found {}",
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                for argument in arguments {
                    expect_type(
                        Type::Str,
                        expression_type(argument, names, functions, moved, borrowed, false)?,
                        argument.span,
                    )?;
                }
                return Ok(Type::Bool);
            }
            if name == "chr" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`chr` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::Str);
            }
            if name == "to_str" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`to_str` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let ty = expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
                if !matches!(ty, Type::I64 | Type::F64 | Type::Bool) {
                    return Err(error(
                        "E0235",
                        format!(
                            "`to_str` expects i64, f64, or bool, found `{}`",
                            ty.source_name()
                        ),
                        arguments[0].span,
                        None,
                    ));
                }
                return Ok(Type::Str);
            }
            if name == "rand_f64" {
                if !arguments.is_empty() {
                    return Err(error(
                        "E0227",
                        "`rand_f64` expects no arguments",
                        expression.span,
                        None,
                    ));
                }
                return Ok(Type::F64);
            }
            if name == "rand_i64" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`rand_i64` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::I64);
            }
            if name == "rand_seed" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`rand_seed` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::I64,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::Unit);
            }
            if name == "write_f64s" {
                if arguments.len() != 2 {
                    return Err(error(
                        "E0227",
                        format!(
                            "`write_f64s` expects 2 arguments, found {}",
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::Str,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                expect_type(
                    Type::ArrayF64,
                    expression_type(&arguments[1], names, functions, moved, borrowed, false)?,
                    arguments[1].span,
                )?;
                return Ok(Type::Bool);
            }
            if name == "read_f64s" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`read_f64s` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                expect_type(
                    Type::Str,
                    expression_type(&arguments[0], names, functions, moved, borrowed, false)?,
                    arguments[0].span,
                )?;
                return Ok(Type::ArrayF64);
            }
            if name == "input" {
                if !arguments.is_empty() {
                    return Err(error(
                        "E0227",
                        "`input` expects no arguments",
                        expression.span,
                        None,
                    ));
                }
                return Ok(Type::Str);
            }
            if let Some((arity, numeric)) = math_builtin(name) {
                if arguments.len() != arity {
                    return Err(error(
                        "E0227",
                        format!(
                            "`{name}` expects {arity} argument(s), found {}",
                            arguments.len()
                        ),
                        expression.span,
                        None,
                    ));
                }
                if numeric {
                    let ty =
                        expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
                    if !matches!(ty, Type::I64 | Type::F64) {
                        return Err(error(
                            "E0235",
                            format!("`{name}` expects i64 or f64, found `{}`", ty.source_name()),
                            arguments[0].span,
                            None,
                        ));
                    }
                    for argument in &arguments[1..] {
                        expect_type(
                            ty,
                            expression_type(argument, names, functions, moved, borrowed, false)?,
                            argument.span,
                        )?;
                    }
                    return Ok(ty);
                }
                for argument in arguments {
                    expect_type(
                        Type::F64,
                        expression_type(argument, names, functions, moved, borrowed, false)?,
                        argument.span,
                    )?;
                }
                return Ok(Type::F64);
            }
            if name == "clone" {
                if arguments.len() != 1 {
                    return Err(error(
                        "E0227",
                        format!("`clone` expects 1 argument, found {}", arguments.len()),
                        expression.span,
                        None,
                    ));
                }
                let ty = expression_type(&arguments[0], names, functions, moved, borrowed, false)?;
                if !managed(ty) {
                    return Err(error(
                        "E0231",
                        format!(
                            "`clone` expects a string or array, found `{}`",
                            ty.source_name()
                        ),
                        arguments[0].span,
                        None,
                    ));
                }
                return Ok(ty);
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
                    expression_type(argument, names, functions, moved, borrowed, false)?,
                    argument.span,
                )?;
            }
            Ok(function.return_type)
        }
    }
}

/// Types whose values own heap memory and therefore move instead of copy.
fn managed(ty: Type) -> bool {
    matches!(ty, Type::Str) || ty.array_element().is_some()
}

/// Math builtins. Returns `(arity, numeric)` where `numeric` marks the
/// generic i64/f64 operations (`abs`, `min`, `max`, `clamp`) as opposed to
/// the f64-only libm wrappers.
fn math_builtin(name: &str) -> Option<(usize, bool)> {
    Some(match name {
        "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "ln" | "log2" | "log10"
        | "floor" | "ceil" | "round" | "trunc" | "exp" | "tanh" | "sigmoid" => (1, false),
        "pow" | "atan2" | "fmod" => (2, false),
        "abs" => (1, true),
        "min" | "max" => (2, true),
        "clamp" => (3, true),
        _ => return None,
    })
}

/// Map the `new_*` builtins to the array type they construct.
fn new_array_type(name: &str) -> Option<Type> {
    match name {
        "new_i64" => Some(Type::ArrayI64),
        "new_f64" => Some(Type::ArrayF64),
        "new_bool" => Some(Type::ArrayBool),
        "new_str" => Some(Type::ArrayStr),
        _ => None,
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
