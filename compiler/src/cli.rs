use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitCode},
    time::Instant,
};

use clap::{CommandFactory, Parser, Subcommand};

use crate::{codegen, diagnostics, project, semantic, toolchain};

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
        /// Gold source file; defaults to package.entry in the project manifest (melt.toml or Gold.toml).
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
        /// Gold source file; defaults to package.entry in the project manifest (melt.toml or Gold.toml).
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
        /// Arguments to pass to the program, after `--` (e.g. `melt run app.gold -- --flag value`).
        #[arg(last = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
    /// Create a Gold project or package in a directory.
    Init {
        /// Directory to initialize; defaults to the current directory.
        path: Option<PathBuf>,
    },
    /// Add a local Gold package dependency to the project manifest.
    Add {
        /// Import name when --path is used, or a local package directory.
        package: String,
        /// Local package directory containing melt.toml or Gold.toml and its source.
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
    /// Format Gold source files in place (canonical layout; `#` comments are refused, see E0600).
    Fmt {
        /// Files to format; defaults to the project entry point.
        files: Vec<PathBuf>,
        /// Report files that would change and exit nonzero, without writing.
        #[arg(long)]
        check: bool,
    },
}

struct CheckedProgram {
    loaded: project::LoadedProgram,
    function_count: usize,
}

pub fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            match &error {
                diagnostics::MeltError::Child(code) if *code > 0 => {
                    ExitCode::from(u8::try_from(*code).unwrap_or(1))
                }
                _ => ExitCode::FAILURE,
            }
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
            let source = resolve_source(source, quiet)?;
            compile(&source, output.as_deref(), release, quiet, verbose)?;
        }
        Some(Commands::Check { source }) => {
            let source = resolve_source(source, false)?;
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
            args,
        }) => {
            let source = match source {
                Some(path) => resolve_local_source(&path, quiet),
                None => project::manifest_entry(None)?,
            };
            if is_gold_source(&source) {
                let result = compile(&source, None, release, quiet, verbose)?;
                if !quiet {
                    eprintln!("[melt] running {}", result.display());
                }
                run_executable(&result, &args)?;
            } else {
                if !quiet {
                    eprintln!("[melt] running {}", source.display());
                }
                run_executable(&source, &args)?;
            }
        }
        Some(Commands::Init { path }) => {
            let path = path.unwrap_or(std::env::current_dir()?);
            project::init_project(&path)?;
            println!("[melt] initialized Gold project in {}", path.display());
            println!("[melt] next: melt run");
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
            println!(
                "[melt] added Gold dependency `{name}` from {}",
                path.display()
            );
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
            println!("[melt] cleaned .melt/build");
        }
        Some(Commands::Lsp) => crate::lsp::run().map_err(diagnostics::MeltError::Io)?,
        Some(Commands::Fmt { files, check }) => {
            let mut targets: Vec<PathBuf> = Vec::new();
            if files.is_empty() {
                targets.push(resolve_source(None, false)?);
            } else {
                for file in &files {
                    targets.push(resolve_local_source(file, false));
                }
            }
            let mut changed = false;
            for path in &targets {
                let source = fs::read_to_string(path)?;
                let formatted = crate::format::format_source(&source)
                    .map_err(|diagnostic| diagnostics::MeltError::Io(diagnostic.to_string()))?;
                if formatted != source {
                    changed = true;
                    if check {
                        println!("[melt] would reformat {}", path.display());
                    } else {
                        fs::write(path, &formatted)?;
                        println!("[melt] formatted {}", path.display());
                    }
                }
            }
            if check && changed {
                return Err(diagnostics::MeltError::Child(1));
            }
        }
        None => Cli::command()
            .print_help()
            .map_err(diagnostics::MeltError::from)?,
    }
    Ok(())
}

fn resolve_source(source: Option<PathBuf>, quiet: bool) -> Result<PathBuf, diagnostics::MeltError> {
    match source {
        Some(source) => Ok(resolve_local_source(&source, quiet)),
        None => project::manifest_entry(None),
    }
}

/// Resolve an explicit source path locally when the exact path does not
/// exist: extensionless names gain `.gold`/`.gld`, and the file is looked
/// up under `gold/`, `src/`, and `examples/` next to the given directory
/// and relative to the current directory (so `BenchTest/mandel.gold`
/// finds `BenchTest/gold/mandel.gold`, `hello.gold` finds
/// `examples/hello.gold`, and `mandel` finds `gold/mandel.gold`).
/// Local filesystem only — never the network or the registry. Returns the
/// original path when nothing is found so the usual not-found diagnostic
/// names what the user actually typed.
fn resolve_local_source(path: &Path, quiet: bool) -> PathBuf {
    if path.exists() {
        return path.to_path_buf();
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut push = |candidate: PathBuf| {
        if !candidates.contains(&candidate) {
            candidates.push(candidate);
        }
    };
    let has_extension = path.extension().is_some();
    if !has_extension {
        push(path.with_extension("gold"));
        push(path.with_extension("gld"));
    }
    if let (Some(parent), Some(base)) = (path.parent(), path.file_name()) {
        for dir in ["gold", "src"] {
            let candidate = parent.join(dir).join(base);
            push(candidate.clone());
            if !has_extension {
                push(candidate.with_extension("gold"));
                push(candidate.with_extension("gld"));
            }
        }
    }
    for dir in ["gold", "src", "examples"] {
        let candidate = Path::new(dir).join(path);
        push(candidate.clone());
        if !has_extension {
            push(candidate.with_extension("gold"));
            push(candidate.with_extension("gld"));
        }
    }
    match candidates.iter().find(|candidate| candidate.is_file()) {
        Some(found) => {
            if !quiet {
                eprintln!("[melt] found {} for {}", found.display(), path.display());
            }
            found.clone()
        }
        None => path.to_path_buf(),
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
    let (project_name, project_version) = project_identity(source_path);
    if !quiet {
        match &project_version {
            Some(version) => eprintln!("[melt] {project_name} {version}"),
            None => eprintln!("[melt] {project_name}"),
        }
    }
    let load_started = Instant::now();
    let loaded = project::load_program(source_path)?;
    let load_elapsed = load_started.elapsed();
    if !quiet {
        eprintln!("[melt] gathering {} source file(s)", loaded.sources.len());
        for module in &loaded.modules {
            eprintln!("[melt] compiling {module}");
        }
    }
    let check_started = Instant::now();
    semantic::check(&loaded.program)
        .map_err(|error| project::render_diagnostic(&loaded.sources, error))?;
    let check_elapsed = check_started.elapsed();
    if !quiet {
        eprintln!(
            "[melt] checked {} function(s)",
            loaded.program.functions.len()
        );
    }
    if verbose && !quiet {
        eprintln!("[melt:debug] load: {:.3} s", load_elapsed.as_secs_f64());
        eprintln!("[melt:debug] check: {:.3} s", check_elapsed.as_secs_f64());
    }
    let codegen_started = Instant::now();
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
    if verbose && !quiet {
        eprintln!(
            "[melt:debug] codegen: {:.3} s",
            codegen_started.elapsed().as_secs_f64()
        );
        eprintln!("[melt:debug] LLVM IR: {}", ir_path.display());
    }

    // Native (Rust) packages: compile each to a static library that the
    // linker resolves `{package}__{function}` symbols against.
    let link_started = Instant::now();
    let mut native_libs = Vec::new();
    for unit in &loaded.native_units {
        let library = toolchain::build_native_unit(unit, &build_dir, release)
            .map_err(diagnostics::MeltError::Backend)?;
        if verbose && !quiet {
            eprintln!("[melt:debug] {} -> {}", unit.lib_name, library.display());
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
        eprintln!("[melt:debug] clang: {clang_version}");
    }
    if !quiet {
        eprintln!("[melt] linking {}", executable.display());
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
    if verbose && !quiet {
        eprintln!(
            "[melt:debug] link: {:.3} s",
            link_started.elapsed().as_secs_f64()
        );
    }
    if !quiet {
        eprintln!(
            "[melt] done in {:.3}s",
            build_started.elapsed().as_secs_f64()
        );
        if verbose {
            eprintln!("[melt:debug] executable: {}", executable.display());
        }
    }
    Ok(executable)
}

/// Display identity for build logging: the manifest's `name`/`version` when
/// the source belongs to a project, otherwise the source file stem.
fn project_identity(source_path: &Path) -> (String, Option<String>) {
    let start = source_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if let Some(manifest_path) = project::find_manifest(Some(start))
        && let Ok(manifest) = project::read_manifest(&manifest_path)
    {
        return (manifest.name, Some(manifest.version));
    }
    let stem = source_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "main".to_owned());
    (stem, None)
}

/// Build artifacts live in `<project>/.melt/build/<name>-<version>` when the
/// source belongs to a project (just `<name>` when the manifest carries no
/// version, and the source file stem for ad-hoc files), otherwise in
/// `./.melt/build/<stem>`. One folder per project version lets several
/// versions of the same project coexist in a single `.melt/` state root
/// instead of overwriting each other's executables.
fn build_dir_for(source_path: &Path) -> PathBuf {
    let (name, version) = project_identity(source_path);
    let subdir = build_subdir(&name, version.as_deref());
    let start = source_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty());
    if let Some(manifest) = start.and_then(|dir| project::find_manifest(Some(dir)))
        && let Some(root) = manifest.parent()
    {
        return root.join(".melt").join("build").join(subdir);
    }
    Path::new(".melt").join("build").join(subdir)
}

/// Folder name for one project version: `name-version`, sanitized so a
/// manifest value can never escape the build root.
fn build_subdir(name: &str, version: Option<&str>) -> String {
    let raw = match version {
        Some(version) if !version.trim().is_empty() => format!("{name}-{version}"),
        _ => name.to_owned(),
    };
    let sanitized: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let sanitized = sanitized.trim_matches('.');
    if sanitized.is_empty() {
        "main".to_owned()
    } else {
        sanitized.to_owned()
    }
}

fn run_executable(path: &Path, args: &[String]) -> Result<(), diagnostics::MeltError> {
    let status = Command::new(path).args(args).status().map_err(|error| {
        diagnostics::MeltError::Io(format!("could not run {}: {error}", path.display()))
    })?;
    if !status.success() {
        return Err(diagnostics::MeltError::Child(status.code().unwrap_or(1)));
    }
    Ok(())
}
