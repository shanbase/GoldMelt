//! Local, stdio based language server for Gold editors.
//!
//! The server intentionally shares the compiler lexer, parser, and semantic
//! checker so editor diagnostics follow the same rules as `melt check`.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use lsp_server::{Connection, Message, Notification, Response};
use serde_json::{Value, json};

use crate::{
    ast::{Program, Statement, StatementKind},
    lexer::{self, Span},
    parser, semantic,
};

#[derive(Clone)]
struct Document {
    text: String,
    version: i64,
}

pub fn run() -> Result<(), String> {
    let (connection, io_threads) = Connection::stdio();
    let capabilities = json!({
        "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
        "completionProvider": { "triggerCharacters": [".", "(", ":"] },
        "signatureHelpProvider": { "triggerCharacters": ["(", ","] },
        "hoverProvider": true,
        "definitionProvider": true,
        "documentSymbolProvider": true,
        "workspace": { "workspaceFolders": { "supported": true, "changeNotifications": true } }
    });
    let initialization = connection
        .initialize(capabilities)
        .map_err(|error| error.to_string())?;
    let _client_capabilities = initialization;
    let mut documents: HashMap<String, Document> = HashMap::new();

    for message in &connection.receiver {
        match message {
            Message::Request(request) => {
                if connection
                    .handle_shutdown(&request)
                    .map_err(|error| error.to_string())?
                {
                    break;
                }
                let result = match request.method.as_str() {
                    "textDocument/completion" => completion(&request.params, &documents),
                    "textDocument/signatureHelp" => signature_help(&request.params, &documents),
                    "textDocument/hover" => hover(&request.params, &documents),
                    "textDocument/definition" => definition(&request.params, &documents),
                    "textDocument/documentSymbol" => document_symbols(&request.params, &documents),
                    _ => Value::Null,
                };
                connection
                    .sender
                    .send(Message::Response(Response::new_ok(request.id, result)))
                    .map_err(|error| error.to_string())?;
            }
            Message::Notification(notification) => match notification.method.as_str() {
                "textDocument/didOpen" => {
                    let doc = &notification.params["textDocument"];
                    let uri = string(&doc["uri"]);
                    let version = doc["version"].as_i64().unwrap_or(0);
                    documents.insert(
                        uri.clone(),
                        Document {
                            text: string(&doc["text"]),
                            version,
                        },
                    );
                    publish_diagnostics(&connection, &uri, documents.get(&uri).expect("inserted"))?;
                }
                "textDocument/didChange" => {
                    let doc = &notification.params["textDocument"];
                    let uri = string(&doc["uri"]);
                    if let Some(change) = notification.params["contentChanges"]
                        .as_array()
                        .and_then(|changes| changes.last())
                    {
                        let version = doc["version"].as_i64().unwrap_or(0);
                        documents.insert(
                            uri.clone(),
                            Document {
                                text: string(&change["text"]),
                                version,
                            },
                        );
                        publish_diagnostics(
                            &connection,
                            &uri,
                            documents.get(&uri).expect("inserted"),
                        )?;
                    }
                }
                "textDocument/didClose" => {
                    let uri = string(&notification.params["textDocument"]["uri"]);
                    documents.remove(&uri);
                    notify(
                        &connection,
                        "textDocument/publishDiagnostics",
                        json!({"uri": uri, "diagnostics": []}),
                    )?;
                }
                "textDocument/didSave" => {
                    let uri = string(&notification.params["textDocument"]["uri"]);
                    if let Some(doc) = documents.get(&uri) {
                        publish_diagnostics(&connection, &uri, doc)?;
                    }
                }
                _ => {}
            },
            Message::Response(_) => {}
        }
    }
    io_threads.join().map_err(|error| error.to_string())?;
    Ok(())
}

fn notify(connection: &Connection, method: &str, params: Value) -> Result<(), String> {
    connection
        .sender
        .send(Message::Notification(Notification::new(
            method.to_owned(),
            params,
        )))
        .map_err(|error| error.to_string())
}

fn string(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn uri(params: &Value) -> String {
    string(&params["textDocument"]["uri"])
}

fn document<'a>(
    params: &Value,
    documents: &'a HashMap<String, Document>,
) -> Option<(String, &'a Document)> {
    let uri = uri(params);
    documents.get(&uri).map(|doc| (uri, doc))
}

fn parse(text: &str) -> Result<Program, crate::diagnostics::Diagnostic> {
    parser::parse(lexer::lex_with_source_id(text, 0)?)
}

fn publish_diagnostics(connection: &Connection, uri: &str, doc: &Document) -> Result<(), String> {
    let diagnostics = match lexer::lex_with_source_id(&doc.text, 0).and_then(parser::parse) {
        Ok(program) if program.imports.is_empty() => match semantic::check(&program) {
            Ok(()) => Vec::new(),
            Err(error) => vec![diagnostic_value(
                error.code,
                &error.message,
                error.span.line,
                error.span.column,
                error.help.as_deref(),
            )],
        },
        Ok(_) => Vec::new(),
        Err(error) => vec![diagnostic_value(
            error.code,
            &error.message,
            error.span.line,
            error.span.column,
            error.help.as_deref(),
        )],
    };
    notify(
        connection,
        "textDocument/publishDiagnostics",
        json!({"uri": uri, "version": doc.version, "diagnostics": diagnostics}),
    )
}

fn diagnostic_value(
    code: &str,
    message: &str,
    line: usize,
    column: usize,
    help: Option<&str>,
) -> Value {
    let text = help
        .map(|help| format!("{message}\nHelp: {help}"))
        .unwrap_or_else(|| message.to_owned());
    json!({ "range": { "start": {"line": line.saturating_sub(1), "character": column.saturating_sub(1)}, "end": {"line": line.saturating_sub(1), "character": column} }, "severity": 1, "code": code, "source": "melt", "message": text })
}

fn completion(params: &Value, documents: &HashMap<String, Document>) -> Value {
    let Some((doc_uri, doc)) = document(params, documents) else {
        return json!([]);
    };
    let mut items = Vec::new();
    for (label, detail) in [
        ("fn", "Declare a function"),
        ("def", "Declare a function"),
        ("let", "Declare a variable"),
        ("if", "Conditional block"),
        ("elif", "Additional condition"),
        ("else", "Fallback block"),
        ("while", "While loop"),
        ("for", "Range loop"),
        ("in", "Range operator"),
        ("return", "Return from a function"),
        ("break", "Exit a loop"),
        ("continue", "Continue a loop"),
        ("import", "Import a package or module"),
        ("as", "Set an import alias"),
        ("and", "Boolean conjunction"),
        ("or", "Boolean disjunction"),
        ("not", "Boolean negation"),
        ("i64", "64-bit signed integer"),
        ("f64", "64-bit float"),
        ("bool", "Boolean"),
        ("str", "UTF-8 string"),
        ("unit", "No return value"),
        ("print", "Print a value"),
        ("len", "Get string or array length"),
        ("input", "Read a line from standard input"),
        ("assert", "Stop if a condition is false"),
        ("to_str", "Convert a number to text"),
        ("to_i64", "Convert a float to integer"),
        ("to_f64", "Convert an integer to float"),
        ("arg_count", "Number of command-line arguments"),
        ("arg_at", "Command-line argument by index"),
        ("exit", "Exit the program with a status code"),
    ] {
        items.push(json!({"label":label,"kind":14,"detail":detail}));
    }
    let mut seen_functions = HashSet::new();
    if let Ok(program) = parse(&doc.text) {
        if let Ok(tokens) = lexer::lex_with_source_id(&doc.text, 0) {
            for (index, token) in tokens.iter().enumerate() {
                if matches!(token.kind, lexer::Kind::Let | lexer::Kind::For)
                    && let Some(next) = tokens.get(index + 1)
                    && let lexer::Kind::Name(name) = &next.kind
                {
                    items.push(json!({"label":name,"kind":6,"detail":"Local variable"}));
                }
            }
        }
        for function in program.functions {
            if !seen_functions.insert(function.name.clone()) {
                continue;
            }
            let signature = format!(
                "fn {}({}) -> {}",
                function.name,
                function
                    .parameters
                    .iter()
                    .map(|param| format!("{}: {}", param.name, param.ty.source_name()))
                    .collect::<Vec<_>>()
                    .join(", "),
                function.return_type.source_name()
            );
            items.push(json!({"label":function.name,"kind":3,"detail":signature,"insertText":format!("{}(", function.name),"insertTextFormat":1}));
        }
    }
    if let Some(path) = file_uri_to_path(&doc_uri)
        && let Ok(loaded) = crate::project::load_program(&path)
    {
        for function in loaded.program.functions {
            if !seen_functions.insert(function.name.clone()) {
                continue;
            }
            let signature = format!(
                "fn {}({}) -> {}",
                function.name,
                function
                    .parameters
                    .iter()
                    .map(|param| format!("{}: {}", param.name, param.ty.source_name()))
                    .collect::<Vec<_>>()
                    .join(", "),
                function.return_type.source_name()
            );
            items.push(json!({"label":function.name,"kind":3,"detail":signature,"insertText":format!("{}(", function.name),"insertTextFormat":1}));
        }
    }
    json!({"isIncomplete":false,"items":items})
}

fn signature_help(params: &Value, documents: &HashMap<String, Document>) -> Value {
    let Some((_, doc)) = document(params, documents) else {
        return Value::Null;
    };
    let line = params["position"]["line"].as_u64().unwrap_or(0) as usize;
    let character = params["position"]["character"].as_u64().unwrap_or(0) as usize;
    let Some(row) = doc.text.lines().nth(line) else {
        return Value::Null;
    };
    let before = row.get(..character.min(row.len())).unwrap_or("");
    let Some(open) = before.rfind('(') else {
        return Value::Null;
    };
    let name = before[..open]
        .trim_end()
        .rsplit(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .next()
        .unwrap_or("");
    if name.is_empty() {
        return Value::Null;
    }
    let function = parse(&doc.text).ok().and_then(|program| {
        program
            .functions
            .into_iter()
            .find(|function| function.name == name)
    });
    let (label, parameters) = if let Some(function) = function {
        let parameters = function
            .parameters
            .iter()
            .map(|param| format!("{}: {}", param.name, param.ty.source_name()))
            .collect::<Vec<_>>();
        (
            format!(
                "{}({}) -> {}",
                function.name,
                parameters.join(", "),
                function.return_type.source_name()
            ),
            parameters,
        )
    } else {
        let builtin = match name {
            "print" => Some(vec!["value: i64 | f64 | bool | str"]),
            "len" => Some(vec!["value: str | array"]),
            "assert" => Some(vec!["condition: bool"]),
            "input" => Some(vec![]),
            "to_str" => Some(vec!["value: i64 | f64"]),
            "to_i64" => Some(vec!["value: f64"]),
            "to_f64" => Some(vec!["value: i64"]),
            "arg_count" => Some(vec![]),
            "arg_at" => Some(vec!["index: i64"]),
            "exit" => Some(vec!["code: i64"]),
            _ => None,
        };
        let Some(parameters) = builtin else {
            return Value::Null;
        };
        (
            format!("{}({})", name, parameters.join(", ")),
            parameters.into_iter().map(str::to_owned).collect(),
        )
    };
    let active_parameter = before[open + 1..].matches(',').count();
    json!({"signatures":[{"label":label,"parameters":parameters.iter().map(|param| json!({"label":param})).collect::<Vec<_>>()}],"activeSignature":0,"activeParameter":active_parameter})
}

fn hover(params: &Value, documents: &HashMap<String, Document>) -> Value {
    let Some((doc_uri, doc)) = document(params, documents) else {
        return Value::Null;
    };
    let Some(word) = word_at(&doc.text, &params["position"]) else {
        return Value::Null;
    };
    if let Ok(program) = parse(&doc.text)
        && let Some(function) = program
            .functions
            .iter()
            .find(|function| function.name == word)
    {
        let signature = format!(
            "fn {}({}) -> {}",
            function.name,
            function
                .parameters
                .iter()
                .map(|param| format!("{}: {}", param.name, param.ty.source_name()))
                .collect::<Vec<_>>()
                .join(", "),
            function.return_type.source_name()
        );
        let mut value = format!("```gold\n{signature}\n```");
        if let Some(doc) = &function.doc {
            value.push_str("\n\n");
            value.push_str(doc);
        }
        return json!({"contents":{"kind":"markdown","value":value}});
    }
    if let Some(path) = file_uri_to_path(&doc_uri)
        && let Ok(loaded) = crate::project::load_program(&path)
        && let Some(function) = loaded
            .program
            .functions
            .iter()
            .find(|function| function.name == word)
    {
        let signature = format!(
            "fn {}({}) -> {}",
            function.name,
            function
                .parameters
                .iter()
                .map(|param| format!("{}: {}", param.name, param.ty.source_name()))
                .collect::<Vec<_>>()
                .join(", "),
            function.return_type.source_name()
        );
        let mut value = format!("```gold\n{signature}\n```");
        if let Some(doc) = &function.doc {
            value.push_str("\n\n");
            value.push_str(doc);
        }
        return json!({"contents":{"kind":"markdown","value":value}});
    }
    let builtin = match word.as_str() {
        "print" => Some("print(value) -> unit"),
        "len" => Some("len(value) -> i64"),
        "input" => Some("input() -> str"),
        "assert" => Some("assert(condition) -> unit"),
        "to_str" => Some("to_str(value) -> str"),
        "to_i64" => Some("to_i64(value) -> i64"),
        "to_f64" => Some("to_f64(value) -> f64"),
        "arg_count" => Some("arg_count() -> i64"),
        "arg_at" => Some("arg_at(index) -> str"),
        "exit" => Some("exit(code) -> unit"),
        _ => None,
    };
    builtin.map(|signature| json!({"contents":{"kind":"markdown","value":format!("**Gold built-in**\n\n`{signature}`")}})).unwrap_or(Value::Null)
}

fn definition(params: &Value, documents: &HashMap<String, Document>) -> Value {
    let Some((doc_uri, doc)) = document(params, documents) else {
        return Value::Null;
    };
    let Some(word) = word_at(&doc.text, &params["position"]) else {
        return Value::Null;
    };
    if let Ok(program) = parse(&doc.text)
        && let Some(function) = program
            .functions
            .iter()
            .find(|function| function.name == word)
    {
        let line = function.span.line.saturating_sub(1);
        let start = name_column(
            &doc.text,
            line,
            function.span.column.saturating_sub(1),
            &function.name,
        );
        return location_value(&doc_uri, line, start, function.name.chars().count());
    }
    if let Ok(program) = parse(&doc.text) {
        let cursor_line = params["position"]["line"].as_u64().unwrap_or(0) as usize + 1;
        let mut candidates: Vec<&crate::ast::Function> = Vec::new();
        if let Some(containing) = program
            .functions
            .iter()
            .rev()
            .find(|f| f.span.line <= cursor_line)
        {
            candidates.push(containing);
        }
        candidates.extend(program.functions.iter());
        for function in &candidates {
            let found = function
                .parameters
                .iter()
                .find(|param| param.name == word)
                .map(|param| param.span)
                .or_else(|| find_var_in_stmts(&function.body, &word));
            if let Some(span) = found {
                let line = span.line.saturating_sub(1);
                let start = name_column(&doc.text, line, span.column.saturating_sub(1), &word);
                return location_value(&doc_uri, line, start, word.chars().count());
            }
        }
    }
    let Some(path) = file_uri_to_path(&doc_uri) else {
        return Value::Null;
    };
    let Ok(loaded) = crate::project::load_program(&path) else {
        return Value::Null;
    };
    let Some(function) = loaded
        .program
        .functions
        .iter()
        .find(|function| function.name == word)
    else {
        return Value::Null;
    };
    let Some(source) = loaded.sources.get(function.span.source_id) else {
        return Value::Null;
    };
    let line = function.span.line.saturating_sub(1);
    let start = name_column(
        &source.text,
        line,
        function.span.column.saturating_sub(1),
        &function.name,
    );
    location_value(
        &path_to_file_uri(&source.path),
        line,
        start,
        function.name.chars().count(),
    )
}

fn find_var_in_stmts(stmts: &[Statement], word: &str) -> Option<Span> {
    for stmt in stmts {
        match &stmt.kind {
            StatementKind::Let { name, .. } if name == word => return Some(stmt.span),
            StatementKind::ForRange { variable, .. } | StatementKind::ForEach { variable, .. }
                if variable == word =>
            {
                return Some(stmt.span);
            }
            StatementKind::ForRange { body, .. } | StatementKind::ForEach { body, .. } => {
                if let Some(span) = find_var_in_stmts(body, word) {
                    return Some(span);
                }
            }
            StatementKind::While { body, .. } => {
                if let Some(span) = find_var_in_stmts(body, word) {
                    return Some(span);
                }
            }
            StatementKind::If {
                then_body,
                else_body,
                ..
            } => {
                if let Some(span) = find_var_in_stmts(then_body, word) {
                    return Some(span);
                }
                if let Some(span) = find_var_in_stmts(else_body, word) {
                    return Some(span);
                }
            }
            _ => {}
        }
    }
    None
}

fn location_value(uri: &str, line: usize, start: usize, length: usize) -> Value {
    json!({"uri":uri,"range":{"start":{"line":line,"character":start},"end":{"line":line,"character":start + length}}})
}

fn name_column(text: &str, line: usize, from: usize, name: &str) -> usize {
    let row = text.lines().nth(line).unwrap_or("");
    row.get(from..)
        .and_then(|rest| rest.find(name))
        .map(|offset| from + row[from..].chars().take(offset).count())
        .unwrap_or(from)
}

fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file:///")?;
    let mut bytes = Vec::with_capacity(encoded.len());
    let raw = encoded.as_bytes();
    let mut index = 0;
    while index < raw.len() {
        if raw[index] == b'%'
            && index + 2 < raw.len()
            && let Ok(value) =
                u8::from_str_radix(std::str::from_utf8(&raw[index + 1..index + 3]).ok()?, 16)
        {
            bytes.push(value);
            index += 3;
        } else {
            bytes.push(raw[index]);
            index += 1;
        }
    }
    let decoded = String::from_utf8(bytes).ok()?;
    #[cfg(windows)]
    {
        Some(PathBuf::from(decoded.replace('/', "\\")))
    }
    #[cfg(not(windows))]
    {
        Some(PathBuf::from(format!("/{decoded}")))
    }
}

fn path_to_file_uri(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    let absolute = if path.starts_with('/') {
        path
    } else {
        format!("/{path}")
    };
    format!("file://{}", absolute.replace(' ', "%20"))
}

fn document_symbols(params: &Value, documents: &HashMap<String, Document>) -> Value {
    let Some((_, doc)) = document(params, documents) else {
        return json!([]);
    };
    let Ok(program) = parse(&doc.text) else {
        return json!([]);
    };
    json!(program.functions.into_iter().map(|function| {
        let line = function.span.line.saturating_sub(1);
        let start = name_column(&doc.text, line, function.span.column.saturating_sub(1), &function.name);
        let end = doc.text.lines().nth(line).map(str::len).unwrap_or(start);
        json!({"name":function.name,"detail":format!("fn -> {}", function.return_type.source_name()),"kind":12,"range":{"start":{"line":line,"character":start},"end":{"line":line,"character":end}},"selectionRange":{"start":{"line":line,"character":start},"end":{"line":line,"character":start + function.name.len()}}})
    }).collect::<Vec<_>>())
}

fn word_at(text: &str, position: &Value) -> Option<String> {
    let line = position["line"].as_u64()? as usize;
    let character = position["character"].as_u64()? as usize;
    let row = text.lines().nth(line)?;
    let bytes = row.as_bytes();
    if character > bytes.len() {
        return None;
    }
    let mut start = character.min(bytes.len());
    let mut end = start;
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
        start -= 1;
    }
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    (start < end).then(|| row[start..end].to_owned())
}
