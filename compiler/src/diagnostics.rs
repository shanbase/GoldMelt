use std::{fmt, io, path::Path};

use crate::lexer::Span;

#[derive(Debug, thiserror::Error)]
pub enum MeltError {
    #[error("{0}")]
    Io(String),
    #[error("Clang failed while linking the generated program:\n{0}")]
    Backend(String),
    #[error("compiled program exited with status {0}")]
    Child(i32),
}

impl From<io::Error> for MeltError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

pub struct Diagnostic {
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    pub help: Option<String>,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "error[{}]: {} at {}:{}",
            self.code, self.message, self.span.line, self.span.column
        )?;
        if let Some(help) = &self.help {
            write!(f, "\nhelp: {help}")?;
        }
        Ok(())
    }
}

pub fn render(path: &Path, source: &str, diagnostic: Diagnostic) -> MeltError {
    let line = source
        .lines()
        .nth(diagnostic.span.line.saturating_sub(1))
        .unwrap_or("");
    let caret = " ".repeat(diagnostic.span.column.saturating_sub(1)) + "^";
    let help = diagnostic
        .help
        .map(|message| format!("\nhelp: {message}"))
        .unwrap_or_default();
    MeltError::Io(format!(
        "error[{}]: {}\n --> {}:{}:{}\n  |\n{} | {}\n  | {}{}",
        diagnostic.code,
        diagnostic.message,
        path.display(),
        diagnostic.span.line,
        diagnostic.span.column,
        diagnostic.span.line,
        line,
        caret,
        help
    ))
}

pub fn render_source_files(
    sources: &[crate::project::SourceFile],
    diagnostic: Diagnostic,
) -> MeltError {
    if let Some(source) = sources.get(diagnostic.span.source_id) {
        render(&source.path, &source.text, diagnostic)
    } else {
        MeltError::Io(diagnostic.to_string())
    }
}
