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
    Interpolated(Vec<InterpPart>),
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
    LBrace,
    RBrace,
    Colon,
    Comma,
    Dot,
    DotDot,
    DotDotEq,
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
    Amp,
    Pipe,
    Caret,
    Tilde,
    ShiftLeft,
    ShiftRight,
    Indent,
    Dedent,
    Newline,
    DocComment(String),
    Eof,
}

/// One piece of an interpolated string literal: raw text, or the source
/// text of a `{expression}` hole (sub-parsed by the parser).
#[derive(Debug, Clone, PartialEq)]
pub enum InterpPart {
    Lit(String),
    Hole(String),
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
        if offset == bytes.len() {
            continue;
        }
        if line[offset..].starts_with("///") {
            tokens.push(Token {
                kind: Kind::DocComment(line[offset + 3..].trim().to_owned()),
                span: Span {
                    source_id,
                    line: line_no,
                    column: offset + 1,
                },
            });
            continue;
        }
        if bytes[offset] == b'#' {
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
            } else if ch.is_ascii_digit()
                || (ch == '.' && bytes.get(offset + 1).is_some_and(u8::is_ascii_digit))
            {
                // Integers may contain `_` separators (1_000_000); floats may
                // also carry a decimal part and an exponent (1.5e-3, 2e6).
                // Hex integers carry a 0x prefix (0xFF) and leading-dot
                // floats (.5) are floats; ranges (0..10) never take the dot
                // path because a second '.' is not a digit.
                let leading_dot = ch == '.';
                let hex =
                    !leading_dot && ch == '0' && matches!(bytes.get(offset + 1), Some(b'x' | b'X'));
                if hex {
                    offset += 2;
                    let digits_start = offset;
                    while bytes
                        .get(offset)
                        .is_some_and(|b| b.is_ascii_hexdigit() || *b == b'_')
                    {
                        offset += 1;
                    }
                    let cleaned: String = line[digits_start..offset]
                        .chars()
                        .filter(|c| *c != '_')
                        .collect();
                    let value = i64::from_str_radix(&cleaned, 16).map_err(|_| {
                        error(
                            "E0004",
                            "invalid or out-of-range hexadecimal literal",
                            span,
                            None,
                        )
                    })?;
                    Kind::Integer(value)
                } else {
                    if leading_dot {
                        offset += 1;
                    }
                    while bytes
                        .get(offset)
                        .is_some_and(|b| b.is_ascii_digit() || *b == b'_')
                    {
                        offset += 1;
                    }
                    let mut is_float = leading_dot;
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
                    let cleaned: String =
                        line[start..offset].chars().filter(|c| *c != '_').collect();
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
                }
            } else if ch == '"' {
                offset += 1;
                let mut parts: Vec<InterpPart> = Vec::new();
                let mut literal = String::new();
                let mut interpolated = false;
                let mut closed = false;
                while offset < bytes.len() {
                    let next = line[offset..]
                        .chars()
                        .next()
                        .expect("offset is within the line");
                    if next == '"' {
                        offset += 1;
                        closed = true;
                        break;
                    }
                    if next == '\\' {
                        offset += 1;
                        let Some(escaped) = bytes.get(offset).copied().map(char::from) else {
                            break;
                        };
                        offset += 1;
                        match escaped {
                            'n' => literal.push('\n'),
                            'r' => literal.push('\r'),
                            't' => literal.push('\t'),
                            '0' => literal.push('\0'),
                            '\\' => literal.push('\\'),
                            '"' => literal.push('"'),
                            '{' => literal.push('{'),
                            '}' => literal.push('}'),
                            other => {
                                return Err(error(
                                    "E0007",
                                    format!("unknown escape sequence `\\{other}`"),
                                    span,
                                    Some(
                                        "supported escapes are \\n, \\r, \\t, \\0, \\\\, \\\", \\{, and \\}",
                                    ),
                                ));
                            }
                        }
                        continue;
                    }
                    if next == '{' {
                        if matches!(line[offset + 1..].chars().next(), Some('{')) {
                            literal.push('{');
                            offset += 2;
                            continue;
                        }
                        // A hole must start (after optional spaces) with an
                        // expression starter, and a closing brace must exist
                        // before the string ends; otherwise `{` is literal
                        // text, so JSON like "{\"a\":1}" stays a plain string.
                        let mut probe = offset + 1;
                        while bytes.get(probe) == Some(&b' ') {
                            probe += 1;
                        }
                        let starter = bytes.get(probe).copied().map(char::from);
                        let starts_hole = matches!(starter, Some(c) if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '(' || c == '-');
                        let mut hole_end: Option<usize> = None;
                        if starts_hole {
                            let mut scan = probe;
                            let mut depth = 1usize;
                            while scan < bytes.len() {
                                let hole_char = line[scan..]
                                    .chars()
                                    .next()
                                    .expect("offset is within the line");
                                scan += hole_char.len_utf8();
                                match hole_char {
                                    '"' => {
                                        // Skip a nested string: braces inside
                                        // it do not affect the hole's depth.
                                        while scan < bytes.len() {
                                            let inner = line[scan..]
                                                .chars()
                                                .next()
                                                .expect("offset is within the line");
                                            scan += inner.len_utf8();
                                            if inner == '\\' {
                                                if let Some(esc) = line[scan..].chars().next() {
                                                    scan += esc.len_utf8();
                                                }
                                                continue;
                                            }
                                            if inner == '"' {
                                                break;
                                            }
                                        }
                                    }
                                    '{' => depth += 1,
                                    '}' => {
                                        depth -= 1;
                                        if depth == 0 {
                                            hole_end = Some(scan);
                                            break;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        if let Some(end) = hole_end {
                            interpolated = true;
                            parts.push(InterpPart::Lit(std::mem::take(&mut literal)));
                            parts.push(InterpPart::Hole(line[offset + 1..end - 1].to_owned()));
                            offset = end;
                            continue;
                        }
                        literal.push('{');
                        offset += 1;
                        continue;
                    }
                    offset += next.len_utf8();
                    literal.push(next);
                }
                if !closed {
                    return Err(error("E0005", "unterminated string literal", span, None));
                }
                if interpolated {
                    parts.push(InterpPart::Lit(literal));
                    Kind::Interpolated(parts)
                } else {
                    Kind::String(literal)
                }
            } else {
                offset += 1;
                match ch {
                    '(' => Kind::LParen,
                    ')' => Kind::RParen,
                    '[' => Kind::LBracket,
                    ']' => Kind::RBracket,
                    '{' => Kind::LBrace,
                    '}' => Kind::RBrace,
                    ':' => Kind::Colon,
                    ',' => Kind::Comma,
                    '.' if bytes.get(offset) == Some(&b'.')
                        && bytes.get(offset + 1) == Some(&b'=') =>
                    {
                        offset += 2;
                        Kind::DotDotEq
                    }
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
                    '<' if bytes.get(offset) == Some(&b'<') => {
                        offset += 1;
                        Kind::ShiftLeft
                    }
                    '<' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::LessEqual
                    }
                    '<' => Kind::Less,
                    '>' if bytes.get(offset) == Some(&b'>') => {
                        offset += 1;
                        Kind::ShiftRight
                    }
                    '>' if bytes.get(offset) == Some(&b'=') => {
                        offset += 1;
                        Kind::GreaterEqual
                    }
                    '>' => Kind::Greater,
                    '&' => Kind::Amp,
                    '|' => Kind::Pipe,
                    '^' => Kind::Caret,
                    '~' => Kind::Tilde,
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
