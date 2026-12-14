use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::Instant,
};

use clap::{CommandFactory, Parser, Subcommand};

use melt::{codegen, diagnostics, project, semantic, toolchain};

const MEMORY_RUNTIME: &str = include_str!("runtime/memory.c");
const PLATFORM_RUNTIME: &str = include_str!("runtime/platform.c");
const GUI_RUNTIME: &str = include_str!("runtime/gui.c");

#[derive(Parser)]
#[command(
    name = "melt",
    version,
    about = "The Gold programming language compiler",
    after_help = "Sources use .gold (preferred) or .gld (legacy). Run `melt help` for commands."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Compile a Gold source file or project to a native executable.
    Build {
        /// Gold source file; defaults to package.entry in Gold.toml.
        source: Option<PathBuf>,
        #[arg(long)]
        release: bool,
        #[arg(short, long)]
        output: Option<PathBuf>,
        /// Suppress compiler progress output.
        #[arg(short, long)]
        quiet: bool,
        /// Show detailed compilation stages, tool versions, and artifacts.
        #[arg(short, long)]
        verbose: bool,
    },
    /// Check a Gold source file or project without producing an executable.
    Check {
        /// Gold source file; defaults to package.entry in Gold.toml.
        source: Option<PathBuf>,
    },
    /// Compile and run Gold source, or run an existing native executable.
    Run {
        /// Gold source file, executable, or project entry point.
        source: Option<PathBuf>,
        #[arg(long)]
        release: bool,
        /// Suppress compiler progress output; only the program's own output is shown.
        #[arg(short, long)]
        quiet: bool,
        /// Show detailed compilation stages, tool versions, and artifacts.
        #[arg(short, long)]
        verbose: bool,
    },
    /// Create a Gold project or package in a directory.
    Init {
        /// Directory to initialize; defaults to the current directory.
        path: Option<PathBuf>,
    },
    /// Add a local Gold package dependency to Gold.toml.
    Add {
        /// Import name when --path is used, or a local package directory.
        package: String,
        /// Local package directory containing Gold.toml and its source.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Import name to use for a local package (defaults to its manifest name).
        #[arg(long = "as", value_name = "NAME")]
        alias: Option<String>,
    },
    /// Remove Melt's generated build directory.
    Clean,
    /// Start the local Language Server Protocol service (stdio).
    Lsp,
}

struct CheckedProgram {
    loaded: project::LoadedProgram,
    function_count: usize,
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
            quiet,
            verbose,
        }) => {
            let source = resolve_source(source)?;
            compile(&source, output.as_deref(), release, quiet, verbose)?;
        }
        Some(Commands::Check { source }) => {
            let source = resolve_source(source)?;
            let checked = load_and_check(&source)?;
            println!(
                "Checked {}: {} Gold source file(s), {} function(s), no errors",
                source.display(),
                checked.loaded.sources.len(),
                checked.function_count
            );
        }
        Some(Commands::Run {
            source,
            release,
            quiet,
            verbose,
        }) => {
            let source = match source {
                Some(path) => path,
                None => project::manifest_entry(None)?,
            };
            if is_gold_source(&source) {
                let result = compile(&source, None, release, quiet, verbose)?;
                run_executable(&result)?;
            } else {
                run_executable(&source)?;
            }
        }
        Some(Commands::Init { path }) => {
            let path = path.unwrap_or(std::env::current_dir()?);
            project::init_project(&path)?;
            println!("Initialized Gold project in {}", path.display());
            println!("Next: melt run");
        }
        Some(Commands::Add {
            package,
            path,
            alias,
        }) => {
            let (name, path) = match path {
                Some(path) => (alias.unwrap_or(package), path),
                None => {
                    let path = PathBuf::from(&package);
                    if !path.is_dir() {
                        return Err(diagnostics::MeltError::Io(format!(
                            "`{package}` is not a local package directory\nhelp: use `melt add PATH` for a local package, or `forge install {package}` for a registry package"
                        )));
                    }
                    let name = match alias {
                        Some(name) => name,
                        None => project::package_name(&path).map_err(diagnostics::MeltError::Io)?,
                    };
                    (name, path)
                }
            };
            project::add_path_dependency(&name, &path)?;
            println!("Added Gold dependency `{name}` from {}", path.display());
        }
        Some(Commands::Clean) => {
            let start = std::env::current_dir()?;
            let directory = project::find_manifest(Some(&start))
                .and_then(|manifest| manifest.parent().map(Path::to_path_buf))
                .unwrap_or(start)
                .join(".melt")
                .join("build");
            if directory.exists() {
                fs::remove_dir_all(directory)?;
            }
            println!("Cleaned .melt/build");
        }
        Some(Commands::Lsp) => melt::lsp::run().map_err(diagnostics::MeltError::Io)?,
        None => Cli::command()
            .print_help()
            .map_err(diagnostics::MeltError::from)?,
    }
    Ok(())
}

fn resolve_source(source: Option<PathBuf>) -> Result<PathBuf, diagnostics::MeltError> {
    match source {
        Some(source) => Ok(source),
        None => project::manifest_entry(None),
    }
}

fn is_gold_source(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|extension| extension.to_str()),
        Some(extension)
            if extension.eq_ignore_ascii_case("gold") || extension.eq_ignore_ascii_case("gld")
    )
}

fn load_and_check(source_path: &Path) -> Result<CheckedProgram, diagnostics::MeltError> {
    let loaded = project::load_program(source_path)?;
    semantic::check(&loaded.program)
        .map_err(|error| project::render_diagnostic(&loaded.sources, error))?;
    let function_count = loaded.program.functions.len();
    Ok(CheckedProgram {
        loaded,
        function_count,
    })
}

fn compile(
    source_path: &Path,
    output: Option<&Path>,
    release: bool,
    quiet: bool,
    verbose: bool,
) -> Result<PathBuf, diagnostics::MeltError> {
    let build_started = Instant::now();
    let loaded = project::load_program(source_path)?;
    if !quiet {
        for module in &loaded.modules {
            eprintln!("   Compiling {module}");
        }
    }
    semantic::check(&loaded.program)
        .map_err(|error| project::render_diagnostic(&loaded.sources, error))?;
    if verbose && !quiet {
        eprintln!(
            "    {} source file(s), {} function(s) checked",
            loaded.sources.len(),
            loaded.program.functions.len()
        );
    }
    let ir = codegen::emit(&loaded.program)
        .map_err(|error| project::render_diagnostic(&loaded.sources, error))?;
    let build_dir = build_dir_for(source_path);
    fs::create_dir_all(&build_dir)?;
    let stem = source_path.file_stem().unwrap_or_default();
    let ir_path = build_dir.join(stem).with_extension("ll");
    fs::write(&ir_path, ir)?;
    // Runtime sources get per-program names so concurrent compiles in the
    // same .melt/build directory cannot read each other's partial writes.
    let runtime_path = build_dir.join(format!("{}.memory.c", stem.to_string_lossy()));
    fs::write(&runtime_path, MEMORY_RUNTIME)?;
    let platform_path = build_dir.join(format!("{}.platform.c", stem.to_string_lossy()));
    fs::write(&platform_path, PLATFORM_RUNTIME)?;
    let gui_path = build_dir.join(format!("{}.gui.c", stem.to_string_lossy()));
    fs::write(&gui_path, GUI_RUNTIME)?;

    // Native (Rust) packages: compile each to a static library that the
    // linker resolves `{package}__{function}` symbols against.
    let mut native_libs = Vec::new();
    for unit in &loaded.native_units {
        let library = toolchain::build_native_unit(unit, &build_dir, release)
            .map_err(diagnostics::MeltError::Backend)?;
        if verbose && !quiet {
            eprintln!("      {} -> {}", unit.lib_name, library.display());
        }
        native_libs.push(library);
    }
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

    let clang = toolchain::resolve_clang().map_err(diagnostics::MeltError::Io)?;
    let clang_version = Command::new(&clang)
        .arg("--version")
        .output()
        .ok()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .to_owned()
        })
        .filter(|version| !version.is_empty())
        .unwrap_or_else(|| clang.display().to_string());
    if verbose && !quiet {
        eprintln!("      {clang_version}");
    }
    let mut command = Command::new(&clang);
    command
        .arg(&ir_path)
        .arg(&runtime_path)
        .arg(&platform_path)
        .arg(&gui_path)
        .args(&native_libs)
        .arg("-o")
        .arg(&executable);
    #[cfg(windows)]
    {
        command.arg("-luser32").arg("-lgdi32").arg("-lcomdlg32");
        if !native_libs.is_empty() {
            // Rust's std on MSVC needs these system libraries; a plain C
            // link does not pull them in.
            for lib in [
                "dbghelp",
                "ntdll",
                "synchronization",
                "userenv",
                "ws2_32",
                "bcrypt",
                "advapi32",
            ] {
                command.arg(format!("-l{lib}"));
            }
        }
    }
    #[cfg(not(windows))]
    command.arg("-lm");
    if release {
        command.arg("-O3");
    } else {
        command.arg("-O0").arg("-g");
    }
    let result = command.output().map_err(|error| {
        diagnostics::MeltError::Io(format!(
            "could not start Clang ({}): {error}",
            clang.display()
        ))
    })?;
    if !result.status.success() {
        let stderr = String::from_utf8_lossy(&result.stderr);
        let stdout = String::from_utf8_lossy(&result.stdout);
        return Err(diagnostics::MeltError::Backend(format!(
            "command: {} {} {} {} {} -o {}\nexit status: {}\n{}{}",
            clang.display(),
            ir_path.display(),
            runtime_path.display(),
            platform_path.display(),
            gui_path.display(),
            executable.display(),
            result.status,
            stdout,
            stderr
        )));
    }
    if verbose && !quiet {
        for stream in [&result.stdout, &result.stderr] {
            let text = String::from_utf8_lossy(stream);
            if !text.trim().is_empty() {
                eprint!("{text}");
            }
        }
    }
    if !quiet {
        eprintln!(
            "    Finished in {:.2}s",
            build_started.elapsed().as_secs_f64()
        );
        if verbose {
            eprintln!("      executable: {}", executable.display());
            eprintln!("      LLVM IR:    {}", ir_path.display());
        }
    }
    Ok(executable)
}

/// Build artifacts live in `<project>/.melt/build` when the source belongs
/// to a project, otherwise in `./.melt/build`.
fn build_dir_for(source_path: &Path) -> PathBuf {
    let start = source_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(manifest) = start.and_then(|dir| project::find_manifest(Some(dir)))
        && let Some(root) = manifest.parent()
    {
        return root.join(".melt").join("build");
    }
    Path::new(".melt").join("build")
}

fn run_executable(path: &Path) -> Result<(), diagnostics::MeltError> {
    let status = Command::new(path).status().map_err(|error| {
        diagnostics::MeltError::Io(format!("could not run {}: {error}", path.display()))
    })?;
    if !status.success() {
        return Err(diagnostics::MeltError::Child(status.code().unwrap_or(1)));
    }
    Ok(())
}
