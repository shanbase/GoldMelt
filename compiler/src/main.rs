use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};

use clap::{CommandFactory, Parser, Subcommand};

mod ast;
mod codegen;
mod diagnostics;
mod lexer;
mod parser;
mod semantic;

#[derive(Parser)]
#[command(
    name = "melt",
    version,
    about = "The Gold programming language compiler"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a Gold source file to a native executable.
    Build {
        source: PathBuf,
        #[arg(long)]
        release: bool,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Check a Gold source file without producing an executable.
    Check { source: PathBuf },
    /// Compile and run a Gold program.
    Run { source: PathBuf },
    /// Remove Melt's generated build directory.
    Clean,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), diagnostics::MeltError> {
    match cli.command {
        Some(Commands::Build {
            source,
            release,
            output,
        }) => {
            let executable = compile(&source, output.as_deref(), release)?;
            println!("Built {}", executable.display());
        }
        Some(Commands::Check { source }) => {
            let _ = load_and_check(&source)?;
            println!("{}: no errors", source.display());
        }
        Some(Commands::Run { source }) => {
            let executable = compile(&source, None, false)?;
            let status = Command::new(&executable).status().map_err(|error| {
                diagnostics::MeltError::Io(format!(
                    "could not run {}: {error}",
                    executable.display()
                ))
            })?;
            if !status.success() {
                return Err(diagnostics::MeltError::Child(status.code().unwrap_or(1)));
            }
        }
        Some(Commands::Clean) => {
            let directory = Path::new(".melt");
            if directory.exists() {
                fs::remove_dir_all(directory)?;
            }
            println!("Cleaned .melt");
        }
        None => Cli::command()
            .print_help()
            .map_err(diagnostics::MeltError::from)?,
    }
    Ok(())
}

fn load_and_check(path: &Path) -> Result<(String, ast::Program), diagnostics::MeltError> {
    let source = fs::read_to_string(path).map_err(|error| {
        diagnostics::MeltError::Io(format!("could not read {}: {error}", path.display()))
    })?;
    let tokens = lexer::lex(&source).map_err(|error| diagnostics::render(path, &source, error))?;
    let program =
        parser::parse(tokens).map_err(|error| diagnostics::render(path, &source, error))?;
    semantic::check(&program).map_err(|error| diagnostics::render(path, &source, error))?;
    Ok((source, program))
}

fn compile(
    source_path: &Path,
    output: Option<&Path>,
    release: bool,
) -> Result<PathBuf, diagnostics::MeltError> {
    let (source, program) = load_and_check(source_path)?;
    let ir = codegen::emit(&program)
        .map_err(|error| diagnostics::render(source_path, &source, error))?;
    let build_dir = Path::new(".melt").join("build");
    fs::create_dir_all(&build_dir)?;
    let stem = source_path.file_stem().unwrap_or_default();
    let ir_path = build_dir.join(stem).with_extension("ll");
    fs::write(&ir_path, ir)?;
    let executable = output.map(Path::to_path_buf).unwrap_or_else(|| {
        let name = if cfg!(windows) {
            format!("{}.exe", stem.to_string_lossy())
        } else {
            stem.to_string_lossy().into_owned()
        };
        build_dir.join(name)
    });
    if let Some(parent) = executable.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let clang = std::env::var("MELT_CLANG").unwrap_or_else(|_| "clang".to_owned());
    let mut command = Command::new(&clang);
    command.arg(&ir_path).arg("-o").arg(&executable);
    if release {
        command.arg("-O2");
    } else {
        command.arg("-O0").arg("-g");
    }
    let result = command.output().map_err(|error| {
        diagnostics::MeltError::Io(format!(
            "could not start Clang ({clang}): {error}; install LLVM/Clang or set MELT_CLANG"
        ))
    })?;
    if !result.status.success() {
        let details = String::from_utf8_lossy(&result.stderr);
        return Err(diagnostics::MeltError::Backend(details.trim().to_owned()));
    }
    Ok(executable)
}
