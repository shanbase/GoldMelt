use crate::diagnostics::Diagnostic;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub source_id: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Name(String),
    Integer(i64),
    Float(f64),
    String(String),
    Fn,
    Return,
    Let,
    If,
    Elif,
    Else,
    While,
    True,
    False,
    In,
    Import,
    As,
    For,
    Break,
    Continue,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Colon,
    Comma,
    Dot,
    DotDot,
    Arrow,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    Equal,
    EqualEqual,
    BangEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
    Not,
    Indent,
    Dedent,
    Newline,
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: Kind,
    pub span: Span,
}

fn error(
    code: &'static str,
    message: impl Into<String>,
    span: Span,
    help: Option<&str>,
) -> Diagnostic {
    Diagnostic {
        code,
        message: message.into(),
        span,
        help: help.map(str::to_owned),
    }
}

pub fn lex_with_source_id(source: &str, source_id: usize) -> Result<Vec<Token>, Diagnostic> {
    let mut tokens = Vec::new();
    let mut indents = vec![0usize];
    for (line_index, line) in source.lines().enumerate() {
        let line_no = line_index + 1;
        let bytes = line.as_bytes();
        let mut offset = 0;
        while bytes.get(offset) == Some(&b' ') {
            offset += 1;
        }
        if bytes.get(offset) == Some(&b'\t') {
            return Err(error(
                "E0001",
                "tabs are not allowed for indentation",
                Span {
                    source_id,
                    line: line_no,
                    column: offset + 1,
                },
                Some("indent blocks with spaces"),
            ));
        }
        if offset == bytes.len() || bytes[offset] == b'#' {
            continue;
        }
        let current = *indents.last().unwrap_or(&0);
        if offset > current {
            indents.push(offset);
            tokens.push(Token {
                kind: Kind::Indent,
                span: Span {
                    source_id,
                    line: line_no,
                    column: 1,
                },
            });
        } else if offset < current {
            while offset < *indents.last().unwrap_or(&0) {
                indents.pop();
                tokens.push(Token {
                    kind: Kind::Dedent,
                    span: Span {
                        source_id,
                        line: line_no,
                        column: offset + 1,
                    },
                });
            }
            if offset != *indents.last().unwrap_or(&0) {
                return Err(error(
                    "E0002",
                    "inconsistent indentation",
                    Span {
                        source_id,
                        line: line_no,
                        column: offset + 1,
                    },
                    None,
                ));
            }
        }
        while offset < bytes.len() {
            let ch = bytes[offset] as char;
            if ch == ' ' {
                offset += 1;
                continue;
            }
            if ch == '#' {
                break;
            }
            let span = Span {
                source_id,
                line: line_no,
                column: line[..offset].chars().count() + 1,
            };
            let start = offset;
            let kind = if ch.is_ascii_alphabetic() || ch == '_' {
                offset += 1;
                while bytes
                    .get(offset)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
                {
                    offset += 1;
                }
                match &line[start..offset] {
                    "fn" | "def" => Kind::Fn,
                    "return" => Kind::Return,
                    "let" => Kind::Let,
                    "if" => Kind::If,
                    "elif" => Kind::Elif,
                    "else" => Kind::Else,
                    "while" => Kind::While,
                    "true" | "True" => Kind::True,
                    "false" | "False" => Kind::False,
                    "in" => Kind::In,
                    "import" => Kind::Import,
                    "as" => Kind::As,
                    "for" => Kind::For,
                    "break" => Kind::Break,
                    "continue" => Kind::Continue,
                    "and" => Kind::And,
                    "or" => Kind::Or,
                    "not" => Kind::Not,
                    name => Kind::Name(name.to_owned()),
                }
            } else if ch.is_ascii_digit() {
                // Integers may contain `_` separators (1_000_000); floats may
                // also carry a decimal part and an exponent (1.5e-3, 2e6).
                while bytes
                    .get(offset)
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'_')
                {
                    offset += 1;
                }
                let mut is_float = false;
                if bytes.get(offset) == Some(&b'.')
                    && bytes.get(offset + 1).is_some_and(u8::is_ascii_digit)
                {
                    is_float = true;
                    offset += 1;
                    while bytes
                        .get(offset)
                        .is_some_and(|b| b.is_ascii_digit() || *b == b'_')
                    {
                        offset += 1;
                    }
                }
                if matches!(bytes.get(offset), Some(b'e' | b'E')) {
                    let exponent_start = offset
                        + 1
                        + usize::from(matches!(bytes.get(offset + 1), Some(b'+' | b'-')));
                    if bytes.get(exponent_start).is_some_and(u8::is_ascii_digit) {
                        is_float = true;
                        offset = exponent_start;
                        while bytes
                            .get(offset)
                            .is_some_and(|b| b.is_ascii_digit() || *b == b'_')
                        {
                            offset += 1;
                        }
                    }
                }
                let cleaned: String = line[start..offset].chars().filter(|c| *c != '_').collect();
                if is_float {
                    let value = cleaned.parse().map_err(|_| {
                        error("E0003", "invalid floating point literal", span, None)
                    })?;
                    Kind::Float(value)
                } else {
                    let value = cleaned.parse().map_err(|_| {
                        error("E0004", "integer literal is out of range", span, None)
                    })?;
                    Kind::Integer(value)
                }
            } else if ch == '"' {
                offset += 1;
                let mut value = String::new();
                let mut closed = false;
                while offset < bytes.len() {
                    let next = line[offset..]
                        .chars()
                        .next()
                        .expect("offset is within the line");
                    offset += next.len_utf8();
                    if next == '"' {
                        closed = true;
                        break;
                    }
                    if next == '\\' {
                        let Some(escaped) = bytes.get(offset).copied().map(char::from) else {
                            break;
                        };
                        offset += 1;
                        match escaped {
                            'n' => value.push('\n'),
                            'r' => value.push('\r'),
                            't' => value.push('\t'),
                            '0' => value.push('\0'),
                            '\\' => value.push('\\'),
                            '"' => value.push('"'),
                            other => {
                                return Err(error(
                                    "E0007",
                                    format!("unknown escape sequence `\\{other}`"),
                                    span,
                                    Some(
                                        "supported escapes are \\n, \\r, \\t, \\0, \\\\, and \\\"",
                                    ),
                                ));
                            }
                        }
                    } else {
                        value.push(next);
                    }
                }
                if !closed {
                    return Err(error("E0005", "unterminated string literal", span, None));
                }
                Kind::String(value)
            } else {
                offset += 1;
                match ch {
                    '(' => Kind::LParen,
                    ')' => Kind::RParen,
                    '[' => Kind::LBracket,
                    ']' => Kind::RBracket,
                    ':' => Kind::Colon,
                    ',' => Kind::Comma,
                    '.' if bytes.get(offset) == Some(&b'.') => {
                        offset += 1;
                        Kind::DotDot
                    }
                    '.' => Kind::Dot,
                    '+' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::PlusEq
                    }
                    '+' => Kind::Plus,
                    '-' if bytes.get(offset) == Some(&b'>') => {
                        offset += 1;
                        Kind::Arrow
                    }
                    '-' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::MinusEq
                    }
                    '-' => Kind::Minus,
                    '*' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::StarEq
                    }
                    '*' => Kind::Star,
                    '/' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::SlashEq
                    }
                    '/' => Kind::Slash,
                    '%' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::PercentEq
                    }
                    '%' => Kind::Percent,
                    '=' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::EqualEqual
                    }
                    '=' => Kind::Equal,
                    '!' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::BangEqual
                    }
                    '<' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::LessEqual
                    }
                    '<' => Kind::Less,
                    '>' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::GreaterEqual
                    }
                    '>' => Kind::Greater,
                    _ => {
                        return Err(error(
                            "E0006",
                            format!("unexpected character `{ch}`"),
                            span,
                            None,
                        ));
                    }
                }
            };
            tokens.push(Token { kind, span });
        }
        tokens.push(Token {
            kind: Kind::Newline,
            span: Span {
                source_id,
                line: line_no,
                column: line.len() + 1,
            },
        });
    }
    let span = Span {
        source_id,
        line: source.lines().count().max(1),
        column: 1,
    };
    while indents.len() > 1 {
        indents.pop();
        tokens.push(Token {
            kind: Kind::Dedent,
            span,
        });
    }
    tokens.push(Token {
        kind: Kind::Eof,
        span,
    });
    Ok(tokens)
}
