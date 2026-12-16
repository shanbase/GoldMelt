use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use crate::{
    ast::{self, Expression, ExpressionKind, Function, Program, Statement, StatementKind},
    diagnostics::{self, Diagnostic, MeltError},
    lexer, parser,
};

/// Legacy manifest file name, still accepted for existing projects.
pub const MANIFEST_FILE: &str = "Gold.toml";
/// Preferred manifest file name written by `melt init`.
pub const PREFERRED_MANIFEST_FILE: &str = "melt.toml";
/// Manifest file names searched (in preference order) in a directory:
/// `melt.toml` wins when both are present.
pub const MANIFEST_FILES: &[&str] = &[PREFERRED_MANIFEST_FILE, MANIFEST_FILE];

/// The manifest file in `dir`, preferring `melt.toml` over `Gold.toml`.
pub fn manifest_in_dir(dir: &Path) -> Option<PathBuf> {
    MANIFEST_FILES
        .iter()
        .map(|name| dir.join(name))
        .find(|path| path.is_file())
}

#[derive(Debug, Clone)]
pub struct SourceFile {
    pub path: PathBuf,
    pub text: String,
}

pub struct LoadedProgram {
    pub program: Program,
    pub sources: Vec<SourceFile>,
    /// Native (Rust/C) libraries that must be compiled and linked.
    pub native_units: Vec<NativeUnit>,
    /// Display names of compiled units in dependency order (packages
    /// first, the main module last); used for build progress logging.
    pub modules: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Manifest {
    pub root: PathBuf,
    pub name: String,
    pub version: String,
    pub entry: PathBuf,
    pub dependencies: HashMap<String, Dependency>,
    pub native: Option<NativeConfig>,
}

/// A `[dependencies]` entry: either a local `path` or a registry
/// `version` resolved from the project's `forge_package/` directory.
#[derive(Debug, Clone)]
pub struct Dependency {
    pub path: Option<PathBuf>,
    pub version: Option<String>,
}

impl Dependency {
    pub fn display(&self) -> String {
        match (&self.path, &self.version) {
            (Some(path), _) => path.display().to_string(),
            (None, Some(version)) => format!("version {version}"),
            (None, None) => String::new(),
        }
    }
}

/// A function exported by a native package, declared in the package manifest.
#[derive(Debug, Clone)]
pub struct NativeFunction {
    pub name: String,
    pub params: Vec<ast::Type>,
    pub ret: ast::Type,
    /// Import names that expose this function. Empty means every name that
    /// resolves to the package (used for merged standard-library packages).
    pub names: Vec<String>,
}

/// `[native]` table of a manifest: the package is implemented in Rust.
#[derive(Debug, Clone)]
pub struct NativeConfig {
    pub language: String,
    /// Rust source path relative to the package root.
    pub source: PathBuf,
    pub functions: Vec<NativeFunction>,
}

/// Where a native package's Rust source lives.
#[derive(Debug, Clone)]
pub enum RustSource {
    /// Source embedded in the compiler (standard library packages).
    Embedded(&'static str),
    /// Source file inside a path dependency.
    Path(PathBuf),
}

/// A resolved native package ready to be compiled and linked.
#[derive(Debug, Clone)]
pub struct NativePackage {
    /// Crate/library name used for the build output and deduplication.
    pub lib_name: String,
    pub source: RustSource,
    /// Cargo.toml to build with `cargo` instead of plain `rustc`.
    pub cargo_toml: Option<PathBuf>,
    pub functions: Vec<NativeFunction>,
}

/// One native library to build during `melt build`.
#[derive(Debug, Clone)]
pub struct NativeUnit {
    pub lib_name: String,
    pub source: RustSource,
    pub cargo_toml: Option<PathBuf>,
}

#[derive(Clone)]
struct ModuleLocation {
    path: PathBuf,
    package_root: Option<PathBuf>,
    embedded_source: Option<&'static str>,
    native: Option<NativePackage>,
    /// LLVM symbol prefix for this module's functions (`{prefix}__{fn}`).
    /// For native packages this is the canonical package name.
    symbol_prefix: String,
}

#[derive(Clone)]
struct ModuleInfo {
    prefix: String,
}

struct Loader {
    sources: Vec<SourceFile>,
    functions: Vec<Function>,
    modules: Vec<String>,
    loaded: HashMap<String, ModuleInfo>,
    active: HashSet<String>,
    next_module_id: usize,
    native_units: Vec<NativeUnit>,
}

pub fn load_program(source_path: &Path) -> Result<LoadedProgram, MeltError> {
    validate_source_extension(source_path)?;
    let path = source_path.canonicalize().map_err(|error| {
        MeltError::Io(format!(
            "could not open source {}: {error}",
            source_path.display()
        ))
    })?;
    let manifest = find_manifest(path.parent())
        .map(|manifest_path| read_manifest(&manifest_path))
        .transpose()?;
    let location = ModuleLocation {
        path,
        package_root: manifest.map(|manifest| manifest.root),
        embedded_source: None,
        native: None,
        symbol_prefix: String::new(),
    };
    let mut loader = Loader {
        sources: Vec::new(),
        functions: Vec::new(),
        modules: Vec::new(),
        loaded: HashMap::new(),
        active: HashSet::new(),
        next_module_id: 0,
        native_units: Vec::new(),
    };
    loader.load_module(location, true)?;
    Ok(LoadedProgram {
        program: Program {
            imports: Vec::new(),
            functions: loader.functions,
        },
        sources: loader.sources,
        native_units: loader.native_units,
        modules: loader.modules,
    })
}

impl Loader {
    fn load_module(
        &mut self,
        location: ModuleLocation,
        root: bool,
    ) -> Result<ModuleInfo, MeltError> {
        let key = location_key(&location);
        if self.active.contains(&key) {
            return Err(MeltError::Io(format!(
                "cyclic Gold import detected while loading {}",
                location.path.display()
            )));
        }
        if let Some(info) = self.loaded.get(&key) {
            return Ok(info.clone());
        }
        self.active.insert(key.clone());
        if let Some(native) = location.native.clone() {
            return self.load_native_module(location, native, key, root);
        }
        let source = match location.embedded_source {
            Some(source) => source.to_owned(),
            None => fs::read_to_string(&location.path).map_err(|error| {
                MeltError::Io(format!(
                    "could not read imported Gold source {}: {error}",
                    location.path.display()
                ))
            })?,
        };
        let source_id = self.sources.len();
        self.sources.push(SourceFile {
            path: location.path.clone(),
            text: source.clone(),
        });
        let tokens = lexer::lex_with_source_id(&source, source_id)
            .map_err(|diagnostic| self.render(diagnostic))?;
        let mut module = parser::parse(tokens).map_err(|diagnostic| self.render(diagnostic))?;

        let prefix = if root {
            String::new()
        } else {
            let prefix = format!("melt_mod{}", self.next_module_id);
            self.next_module_id += 1;
            prefix
        };
        let local_names: HashSet<String> =
            module.functions.iter().map(|f| f.name.clone()).collect();
        let mut import_prefixes = HashMap::new();
        for import in &module.imports {
            if import_prefixes.contains_key(&import.alias) {
                return Err(self.render(Diagnostic {
                    code: "E0400",
                    message: format!("import alias `{}` is declared more than once", import.alias),
                    span: import.span,
                    help: Some("give each imported package a unique alias".to_owned()),
                }));
            }
            let child = self.resolve_import(import, &location)?;
            if self.active.contains(&location_key(&child)) {
                return Err(self.render(Diagnostic {
                    code: "E0405",
                    message: format!("cyclic import of `{}`", import.name),
                    span: import.span,
                    help: Some("remove one of the imports in the cycle".to_owned()),
                }));
            }
            let child_module = self.load_module(child, false)?;
            import_prefixes.insert(import.alias.clone(), child_module.prefix);
        }

        let mut rewritten = Vec::with_capacity(module.functions.len());
        for mut function in module.functions.drain(..) {
            if !root && function.name == "main" {
                return Err(self.render(Diagnostic {
                    code: "E0401",
                    message: "a package cannot define `main`".to_owned(),
                    span: function.span,
                    help: Some(
                        "define the program entry point in the consuming project".to_owned(),
                    ),
                }));
            }
            let old_name = function.name.clone();
            if !root {
                function.name = format!("{prefix}__{old_name}");
            }
            rewrite_block(
                &mut function.body,
                &prefix,
                root,
                &local_names,
                &import_prefixes,
                &self.sources,
            )?;
            rewritten.push(function);
        }
        self.functions.extend(rewritten);
        let display = module_display_name(&location);
        if !self.modules.contains(&display) {
            self.modules.push(display);
        }
        self.active.remove(&key);
        let info = ModuleInfo { prefix };
        self.loaded.insert(key, info.clone());
        Ok(info)
    }

    /// Register a native package: synthesize signature-only function
    /// declarations (`native: true`) so calls type-check and lower to direct
    /// symbol references, and queue the Rust library for the link step.
    fn load_native_module(
        &mut self,
        location: ModuleLocation,
        native: NativePackage,
        key: String,
        root: bool,
    ) -> Result<ModuleInfo, MeltError> {
        let _ = root;
        let source_id = self.sources.len();
        self.sources.push(SourceFile {
            path: location.path.clone(),
            text: format!("// native package {}\n", native.lib_name),
        });
        let span = lexer::Span {
            source_id,
            line: 1,
            column: 1,
        };
        for function in &native.functions {
            if !function.names.is_empty()
                && !function.names.iter().any(|n| n == &location.symbol_prefix)
            {
                continue;
            }
            self.functions.push(Function {
                name: format!("{}__{}", location.symbol_prefix, function.name),
                parameters: function
                    .params
                    .iter()
                    .enumerate()
                    .map(|(index, ty)| ast::Parameter {
                        name: format!("arg{index}"),
                        ty: *ty,
                        span,
                    })
                    .collect(),
                return_type: function.ret,
                body: Vec::new(),
                native: true,
                span,
                doc: None,
            });
        }
        if !self
            .native_units
            .iter()
            .any(|unit| unit.lib_name == native.lib_name)
        {
            self.native_units.push(NativeUnit {
                lib_name: native.lib_name.clone(),
                source: native.source.clone(),
                cargo_toml: native.cargo_toml.clone(),
            });
        }
        if !self.modules.contains(&native.lib_name) {
            self.modules.push(native.lib_name.clone());
        }
        self.active.remove(&key);
        let info = ModuleInfo {
            prefix: location.symbol_prefix.clone(),
        };
        self.loaded.insert(key, info.clone());
        Ok(info)
    }

    fn resolve_import(
        &self,
        import: &ast::Import,
        current: &ModuleLocation,
    ) -> Result<ModuleLocation, MeltError> {
        // Resolution order: declared dependencies, project-local Forge
        // packages, the optional per-user Forge store, built-ins, then
        // sibling modules next to the importing file.
        if let Some(location) = self.declared_dependency(import, current)? {
            return Ok(location);
        }
        if let Some(parent) = current.path.parent()
            && let Some(package_root) = find_forge_package(&import.name, parent)
        {
            return self.package_location(import, package_root);
        }
        if let Ok(user_root) = user_space_root()
            && let Some(package_root) = find_forge_package(&import.name, &user_root)
        {
            return self.package_location(import, package_root);
        }
        if let Some(stdlib) = stdlib_native(&import.name) {
            return Ok(ModuleLocation {
                path: PathBuf::from(format!("<native package {}>", stdlib.name)),
                package_root: None,
                embedded_source: None,
                native: Some(stdlib.package().map_err(|message| {
                    self.render(Diagnostic {
                        code: "E0406",
                        message,
                        span: import.span,
                        help: None,
                    })
                })?),
                // Symbols are namespaced by the name used in `import`, so
                // legacy `g*` names keep their exact original signatures.
                symbol_prefix: import.name.clone(),
            });
        }

        if let Some(parent) = current.path.parent() {
            for candidate in [
                parent.join(format!("{}.gold", import.name)),
                parent.join(format!("{}.gld", import.name)),
                parent.join(&import.name).join("mod.gold"),
                parent.join(&import.name).join("mod.gld"),
            ] {
                if candidate.is_file() {
                    return Ok(ModuleLocation {
                        path: candidate,
                        package_root: current.package_root.clone(),
                        embedded_source: None,
                        native: None,
                        symbol_prefix: String::new(),
                    });
                }
            }
        }

        Err(self.render(Diagnostic {
            code: "E0403",
            message: format!("cannot resolve imported package `{}`", import.name),
            span: import.span,
            help: Some(format!(
                "install it with `forge install {}`, share it with `forge install --user {}`, add a local package with `melt add PATH`, or create a sibling {}.gold module",
                import.name, import.name, import.name
            )),
        }))
    }

    /// Resolve `import` through the importing package's own manifest
    /// `[dependencies]`: a `path` entry points at a local directory, a
    /// `version` entry points at `forge_package/<name>` under that
    /// package's project root.
    fn declared_dependency(
        &self,
        import: &ast::Import,
        current: &ModuleLocation,
    ) -> Result<Option<ModuleLocation>, MeltError> {
        let Some(root) = &current.package_root else {
            return Ok(None);
        };
        let Some(manifest_path) = manifest_in_dir(root) else {
            return Ok(None);
        };
        let manifest = read_manifest(&manifest_path)?;
        let Some(dependency) = manifest.dependencies.get(&import.name) else {
            return Ok(None);
        };
        if let Some(path) = &dependency.path {
            return self.package_location(import, path.clone()).map(Some);
        }
        if dependency.version.is_some() {
            let package_root = root.join(FORGE_PACKAGE_DIR).join(&import.name);
            let package_root = if manifest_in_dir(&package_root).is_some() {
                package_root
            } else if let Ok(user_root) = user_space_root() {
                let user_package = user_root.join(FORGE_PACKAGE_DIR).join(&import.name);
                let user_version = package_version(&user_package).ok();
                if user_version.as_deref() == dependency.version.as_deref() {
                    user_package
                } else {
                    package_root
                }
            } else {
                package_root
            };
            if manifest_in_dir(&package_root).is_none() {
                return Err(self.render(Diagnostic {
                    code: "E0403",
                    message: format!(
                        "package `{}` is declared but not installed in {}",
                        import.name,
                        package_root.display()
                    ),
                    span: import.span,
                    help: Some(format!("run `forge install {}`", import.name)),
                }));
            }
            return self.package_location(import, package_root).map(Some);
        }
        Ok(None)
    }

    /// Build the module location for a package rooted at `package_root`,
    /// detecting native (Rust) packages from their manifest.
    fn package_location(
        &self,
        import: &ast::Import,
        package_root: PathBuf,
    ) -> Result<ModuleLocation, MeltError> {
        let dep_manifest_path = manifest_in_dir(&package_root);
        if let Some(dep_manifest_path) = dep_manifest_path {
            let dep_manifest = read_manifest(&dep_manifest_path)?;
            if let Some(config) = &dep_manifest.native {
                let native =
                    native_package(&dep_manifest, config, &import.name).map_err(|message| {
                        self.render(Diagnostic {
                            code: "E0402",
                            message,
                            span: import.span,
                            help: Some("check the [native] table in this dependency".to_owned()),
                        })
                    })?;
                return Ok(ModuleLocation {
                    path: dep_manifest_path,
                    package_root: Some(package_root),
                    embedded_source: None,
                    native: Some(native),
                    symbol_prefix: import.name.clone(),
                });
            }
        }
        let entry = package_entry(&package_root).map_err(|message| {
            self.render(Diagnostic {
                code: "E0402",
                message,
                span: import.span,
                help: Some(
                    "check the path and melt.toml/Gold.toml in this dependency. Reinstall with `forge install "
                        .to_owned()
                        + &import.name
                        + "` if it came from Forge",
                ),
            })
        })?;
        Ok(ModuleLocation {
            path: entry,
            package_root: Some(package_root),
            embedded_source: None,
            native: None,
            symbol_prefix: String::new(),
        })
    }

    fn render(&self, diagnostic: Diagnostic) -> MeltError {
        diagnostics::render_source_files(&self.sources, diagnostic)
    }
}

fn rewrite_block(
    statements: &mut [Statement],
    prefix: &str,
    root: bool,
    local_names: &HashSet<String>,
    imports: &HashMap<String, String>,
    sources: &[SourceFile],
) -> Result<(), MeltError> {
    for statement in statements {
        match &mut statement.kind {
            StatementKind::Let { value, .. } | StatementKind::Assign { value, .. } => {
                rewrite_expression(value, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::Print(values) => {
                for value in values {
                    rewrite_expression(value, prefix, root, local_names, imports, sources)?;
                }
            }
            StatementKind::IndexAssign {
                array,
                index,
                value,
            } => {
                rewrite_expression(array, prefix, root, local_names, imports, sources)?;
                rewrite_expression(index, prefix, root, local_names, imports, sources)?;
                rewrite_expression(value, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::Return(value) => {
                if let Some(value) = value {
                    rewrite_expression(value, prefix, root, local_names, imports, sources)?;
                }
            }
            StatementKind::If {
                condition,
                then_body,
                else_body,
            } => {
                rewrite_expression(condition, prefix, root, local_names, imports, sources)?;
                rewrite_block(then_body, prefix, root, local_names, imports, sources)?;
                rewrite_block(else_body, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::While { condition, body } => {
                rewrite_expression(condition, prefix, root, local_names, imports, sources)?;
                rewrite_block(body, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::ForRange {
                start, end, body, ..
            } => {
                rewrite_expression(start, prefix, root, local_names, imports, sources)?;
                rewrite_expression(end, prefix, root, local_names, imports, sources)?;
                rewrite_block(body, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::ForEach { iterable, body, .. } => {
                rewrite_expression(iterable, prefix, root, local_names, imports, sources)?;
                rewrite_block(body, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::Expr(expression) => {
                rewrite_expression(expression, prefix, root, local_names, imports, sources)?;
            }
            StatementKind::Break | StatementKind::Continue => {}
        }
    }
    Ok(())
}

fn rewrite_expression(
    expression: &mut Expression,
    prefix: &str,
    root: bool,
    local_names: &HashSet<String>,
    imports: &HashMap<String, String>,
    sources: &[SourceFile],
) -> Result<(), MeltError> {
    match &mut expression.kind {
        ExpressionKind::Unary { value, .. } => {
            rewrite_expression(value, prefix, root, local_names, imports, sources)?;
        }
        ExpressionKind::Binary { left, right, .. } => {
            rewrite_expression(left, prefix, root, local_names, imports, sources)?;
            rewrite_expression(right, prefix, root, local_names, imports, sources)?;
        }
        ExpressionKind::Array(elements) => {
            for element in elements {
                rewrite_expression(element, prefix, root, local_names, imports, sources)?;
            }
        }
        ExpressionKind::Map(entries) => {
            for (key, value) in entries {
                rewrite_expression(key, prefix, root, local_names, imports, sources)?;
                rewrite_expression(value, prefix, root, local_names, imports, sources)?;
            }
        }
        ExpressionKind::Index { array, index } => {
            rewrite_expression(array, prefix, root, local_names, imports, sources)?;
            rewrite_expression(index, prefix, root, local_names, imports, sources)?;
        }
        ExpressionKind::Call { name, arguments } => {
            if let Some((alias, function)) = name.split_once('.') {
                let Some(import_prefix) = imports.get(alias) else {
                    return Err(render_from_sources(
                        sources,
                        Diagnostic {
                            code: "E0404",
                            message: format!("package alias `{alias}` is not imported"),
                            span: expression.span,
                            help: Some(format!("add `import {alias}` at the top of this file")),
                        },
                    ));
                };
                *name = format!("{import_prefix}__{}", function.replace('.', "__"));
            } else if local_names.contains(name) && !root {
                *name = format!("{prefix}__{name}");
            }
            for argument in arguments {
                rewrite_expression(argument, prefix, root, local_names, imports, sources)?;
            }
        }
        ExpressionKind::Integer(_)
        | ExpressionKind::Float(_)
        | ExpressionKind::Bool(_)
        | ExpressionKind::String(_)
        | ExpressionKind::Name(_) => {}
    }
    Ok(())
}

fn module_display_name(location: &ModuleLocation) -> String {
    if let Some(root) = &location.package_root
        && let Some(manifest_path) = manifest_in_dir(root)
        && let Ok(manifest) = read_manifest(&manifest_path)
    {
        return manifest.name;
    }
    location
        .path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| "main".to_owned())
}

/// Directory Forge installs packages into, relative to a project root.
pub const FORGE_PACKAGE_DIR: &str = "forge_package";
/// Project lockfile recording resolved registry package versions.
pub const LOCK_FILE: &str = "forge.lock";

/// Find an installed registry package `forge_package/<name>` by walking
/// up from `start` (a directory). Used as an import resolution step so
/// packages Forge downloaded are visible without manifest path edits,
/// including transitive dependencies of other installed packages.
pub fn find_forge_package(name: &str, start: &Path) -> Option<PathBuf> {
    let start = if start.is_absolute() {
        start.to_path_buf()
    } else {
        std::path::absolute(start).ok()?
    };
    start.ancestors().find_map(|directory| {
        let candidate = directory.join(FORGE_PACKAGE_DIR).join(name);
        manifest_in_dir(&candidate).is_some().then_some(candidate)
    })
}

/// Return the user's optional Gold package store root. By default this is
/// `~/.gold`; `MELT_USERSPACE` can point to another root. Forge packages in
/// the store live under its `forge_package/` directory.
pub fn user_space_root() -> Result<PathBuf, String> {
    let configured = std::env::var_os("MELT_USERSPACE").filter(|path| !path.is_empty());
    let path = if let Some(path) = configured {
        PathBuf::from(path)
    } else {
        let home = std::env::var_os("USERPROFILE")
            .or_else(|| std::env::var_os("HOME"))
            .ok_or_else(|| "could not determine the user's home directory".to_owned())?;
        PathBuf::from(home).join(".gold")
    };
    if path.is_absolute() {
        Ok(path)
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .map_err(|error| format!("could not resolve user package store: {error}"))
    }
}

/// The project root directory containing `start`: nearest ancestor with a
/// manifest (`melt.toml` or `Gold.toml`), falling back to the start directory itself.
pub fn project_root(start: &Path) -> PathBuf {
    if let Some(manifest) = find_manifest(Some(start)) {
        return manifest
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
    }
    start.to_path_buf()
}

pub fn validate_source_extension(path: &Path) -> Result<(), MeltError> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some(extension)
            if extension.eq_ignore_ascii_case("gold") || extension.eq_ignore_ascii_case("gld") =>
        {
            Ok(())
        }
        _ => Err(MeltError::Io(format!(
            "unsupported Gold source extension for {}\nhelp: use `.gold` (preferred) or `.gld` (legacy)",
            path.display()
        ))),
    }
}

/// A standard-library package implemented in Rust and embedded in the
/// compiler. `name` is the canonical package name; legacy `g*` import names
/// resolve to the same package so old code keeps working.
struct StdNative {
    name: &'static str,
    toml: &'static str,
    rust: &'static str,
}

impl StdNative {
    fn package(&self) -> Result<NativePackage, String> {
        let value: toml::Value = self
            .toml
            .parse()
            .map_err(|error| format!("invalid embedded manifest for `{}`: {error}", self.name))?;
        let config = native_config_from_value(&value)
            .map_err(|message| format!("invalid embedded manifest for `{}`: {message}", self.name))?
            .ok_or_else(|| format!("embedded package `{}` has no [native] table", self.name))?;
        Ok(NativePackage {
            lib_name: self.name.to_owned(),
            source: RustSource::Embedded(self.rust),
            cargo_toml: None,
            functions: config.functions,
        })
    }
}

fn stdlib_native(name: &str) -> Option<StdNative> {
    let (name, toml, rust) = match name {
        "math" | "gmath" | "gstats" | "gvec2" | "gunit" | "gtensor" | "grand" | "garray" => (
            "math",
            include_str!("../../packages/math/Gold.toml"),
            include_str!("../../packages/math/src/lib.rs"),
        ),
        "text" | "gtext" | "gtoken" | "gmarkov" => (
            "text",
            include_str!("../../packages/text/Gold.toml"),
            include_str!("../../packages/text/src/lib.rs"),
        ),
        "time" | "gtime" => (
            "time",
            include_str!("../../packages/time/Gold.toml"),
            include_str!("../../packages/time/src/lib.rs"),
        ),
        "term" | "gterm" => (
            "term",
            include_str!("../../packages/term/Gold.toml"),
            include_str!("../../packages/term/src/lib.rs"),
        ),
        "file" | "gfile" => (
            "file",
            include_str!("../../packages/file/Gold.toml"),
            include_str!("../../packages/file/src/lib.rs"),
        ),
        "nn" | "gnn" => (
            "nn",
            include_str!("../../packages/nn/Gold.toml"),
            include_str!("../../packages/nn/src/lib.rs"),
        ),
        "window" | "gwindow" => (
            "window",
            include_str!("../../packages/window/Gold.toml"),
            include_str!("../../packages/window/src/lib.rs"),
        ),
        "json" => (
            "json",
            include_str!("../../packages/json/Gold.toml"),
            include_str!("../../packages/json/src/lib.rs"),
        ),
        "env" => (
            "env",
            include_str!("../../packages/env/Gold.toml"),
            include_str!("../../packages/env/src/lib.rs"),
        ),
        "https" => (
            "https",
            include_str!("../../packages/https/Gold.toml"),
            include_str!("../../packages/https/src/lib.rs"),
        ),
        "httpserver" => (
            "httpserver",
            include_str!("../../packages/httpserver/Gold.toml"),
            include_str!("../../packages/httpserver/src/lib.rs"),
        ),
        "process" => (
            "process",
            include_str!("../../packages/process/Gold.toml"),
            include_str!("../../packages/process/src/lib.rs"),
        ),
        "net" => (
            "net",
            include_str!("../../packages/net/Gold.toml"),
            include_str!("../../packages/net/src/lib.rs"),
        ),
        _ => return None,
    };
    Some(StdNative { name, toml, rust })
}

/// Build a NativePackage from a path dependency's parsed manifest.
/// `symbol` is the dependency name used in `import` statements; exported
/// symbols are `{symbol}__{function}`.
fn native_package(
    manifest: &Manifest,
    config: &NativeConfig,
    symbol: &str,
) -> Result<NativePackage, String> {
    if config.language != "rust" {
        return Err(format!(
            "unsupported native language `{}`; only `rust` is supported",
            config.language
        ));
    }
    let source = manifest.root.join(&config.source);
    if !source.is_file() {
        return Err(format!("native source not found: {}", source.display()));
    }
    let cargo_toml = manifest.root.join("Cargo.toml");
    let lib_name = manifest
        .name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    let _ = symbol;
    Ok(NativePackage {
        lib_name,
        source: RustSource::Path(source),
        cargo_toml: cargo_toml.is_file().then_some(cargo_toml),
        functions: config.functions.clone(),
    })
}

fn type_from_name(name: &str) -> Option<ast::Type> {
    Some(match name {
        "i64" => ast::Type::I64,
        "f64" => ast::Type::F64,
        "bool" => ast::Type::Bool,
        "str" => ast::Type::Str,
        "unit" => ast::Type::Unit,
        "[i64]" => ast::Type::ArrayI64,
        "[f64]" => ast::Type::ArrayF64,
        "[bool]" => ast::Type::ArrayBool,
        "[str]" => ast::Type::ArrayStr,
        _ => return None,
    })
}

/// Parse the `[native]` + `[[native.function]]` tables of a manifest value.
fn native_config_from_value(value: &toml::Value) -> Result<Option<NativeConfig>, String> {
    let Some(native) = value.get("native") else {
        return Ok(None);
    };
    let table = native
        .as_table()
        .ok_or_else(|| "`native` must be a TOML table".to_owned())?;
    let language = table
        .get("language")
        .and_then(toml::Value::as_str)
        .unwrap_or("rust")
        .to_owned();
    let source = table
        .get("source")
        .and_then(toml::Value::as_str)
        .unwrap_or("src/lib.rs");
    let mut functions = Vec::new();
    if let Some(entries) = table.get("function") {
        let entries = entries
            .as_array()
            .ok_or_else(|| "`native.function` must be an array of tables".to_owned())?;
        for entry in entries {
            let entry = entry
                .as_table()
                .ok_or_else(|| "each `native.function` must be a table".to_owned())?;
            let name = entry
                .get("name")
                .and_then(toml::Value::as_str)
                .ok_or_else(|| "`native.function` entry is missing `name`".to_owned())?;
            let mut params = Vec::new();
            if let Some(list) = entry.get("params") {
                for param in list
                    .as_array()
                    .ok_or_else(|| format!("`{name}` params must be an array of types"))?
                {
                    let text = param
                        .as_str()
                        .ok_or_else(|| format!("`{name}` param types must be strings"))?;
                    params.push(
                        type_from_name(text).ok_or_else(|| {
                            format!("`{name}` has unknown parameter type `{text}`")
                        })?,
                    );
                }
            }
            let ret_text = entry
                .get("returns")
                .and_then(toml::Value::as_str)
                .unwrap_or("unit");
            let ret = type_from_name(ret_text)
                .ok_or_else(|| format!("`{name}` has unknown return type `{ret_text}`"))?;
            let mut names = Vec::new();
            if let Some(list) = entry.get("names") {
                for item in list
                    .as_array()
                    .ok_or_else(|| format!("`{name}` names must be an array of strings"))?
                {
                    names.push(
                        item.as_str()
                            .ok_or_else(|| format!("`{name}` names must be strings"))?
                            .to_owned(),
                    );
                }
            }
            functions.push(NativeFunction {
                name: name.to_owned(),
                params,
                ret,
                names,
            });
        }
    }
    Ok(Some(NativeConfig {
        language,
        source: PathBuf::from(source),
        functions,
    }))
}

fn location_key(location: &ModuleLocation) -> String {
    let base = if location.embedded_source.is_some() || location.native.is_some() {
        location.path.to_string_lossy().into_owned()
    } else {
        location
            .path
            .canonicalize()
            .unwrap_or_else(|_| location.path.clone())
            .to_string_lossy()
            .into_owned()
    };
    if location.native.is_some() {
        format!("{base}#{}", location.symbol_prefix)
    } else {
        base
    }
}

pub fn package_entry(root: &Path) -> Result<PathBuf, String> {
    let Some(manifest_path) = manifest_in_dir(root) else {
        return Err(format!(
            "package manifest not found (expected melt.toml or Gold.toml) in {}",
            root.display()
        ));
    };
    let manifest = read_manifest(&manifest_path).map_err(|error| error.to_string())?;
    if let Some(config) = &manifest.native {
        let source = root.join(&config.source);
        if source.is_file() {
            return Ok(source);
        }
        return Err(format!(
            "native source not found for `{}`: {}",
            manifest.name,
            source.display()
        ));
    }
    let entry = root.join("src").join("lib.gold");
    if entry.is_file() {
        return Ok(entry);
    }
    let legacy = root.join("src").join("lib.gld");
    if legacy.is_file() {
        return Ok(legacy);
    }
    Err(format!(
        "Gold package `{}` must provide src/lib.gold (or src/lib.gld)",
        manifest.name
    ))
}

/// Return the package's declared name for the convenient `melt add PATH` form.
pub fn package_name(root: &Path) -> Result<String, String> {
    let Some(manifest_path) = manifest_in_dir(root) else {
        return Err(format!(
            "package manifest not found (expected melt.toml or Gold.toml) in {}",
            root.display()
        ));
    };
    read_manifest(&manifest_path)
        .map(|manifest| manifest.name)
        .map_err(|error| error.to_string())
}

pub fn find_manifest(start: Option<&Path>) -> Option<PathBuf> {
    let start = start
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())?;
    start.ancestors().find_map(manifest_in_dir)
}

pub fn read_manifest(path: &Path) -> Result<Manifest, MeltError> {
    let text = fs::read_to_string(path)
        .map_err(|error| MeltError::Io(format!("could not read {}: {error}", path.display())))?;
    let value: toml::Value = text.parse().map_err(|error| {
        MeltError::Io(format!("invalid Gold manifest {}: {error}", path.display()))
    })?;
    let root = path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .to_path_buf();
    let package = value
        .get("package")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| {
            MeltError::Io(format!("{} must contain a [package] table", path.display()))
        })?;
    let name = package
        .get("name")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| MeltError::Io(format!("{} is missing package.name", path.display())))?;
    let version = package
        .get("version")
        .and_then(toml::Value::as_str)
        .unwrap_or("0.1.0")
        .to_owned();
    let entry = package
        .get("entry")
        .and_then(toml::Value::as_str)
        .unwrap_or("src/main.gold");
    let mut dependencies = HashMap::new();
    if let Some(table) = value.get("dependencies").and_then(toml::Value::as_table) {
        for (dependency, specification) in table {
            let dependency_path = specification
                .get("path")
                .and_then(toml::Value::as_str)
                .map(|value| root.join(value));
            let version = specification
                .as_str()
                .or_else(|| specification.get("version").and_then(toml::Value::as_str))
                .map(str::to_owned);
            if dependency_path.is_none() && version.is_none() {
                return Err(MeltError::Io(format!(
                    "dependency `{dependency}` in {} needs a local `path` or a `version`",
                    path.display()
                )));
            }
            dependencies.insert(
                dependency.clone(),
                Dependency {
                    path: dependency_path,
                    version,
                },
            );
        }
    }
    let native = native_config_from_value(&value).map_err(MeltError::Io)?;
    Ok(Manifest {
        root,
        name: name.to_owned(),
        version,
        entry: PathBuf::from(entry),
        dependencies,
        native,
    })
}

pub fn manifest_entry(start: Option<&Path>) -> Result<PathBuf, MeltError> {
    let path = find_manifest(start).ok_or_else(|| {
        MeltError::Io(
            "no melt.toml or Gold.toml found\nhelp: run `melt init` or pass a source file"
                .to_owned(),
        )
    })?;
    let manifest = read_manifest(&path)?;
    let entry = manifest.root.join(&manifest.entry);
    if !entry.is_file() {
        return Err(MeltError::Io(format!(
            "project entry point not found: {}\nhelp: check package.entry in {}",
            entry.display(),
            path.display()
        )));
    }
    Ok(entry)
}

pub fn init_project(directory: &Path) -> Result<(), MeltError> {
    fs::create_dir_all(directory)?;
    if let Some(existing) = manifest_in_dir(directory) {
        return Err(MeltError::Io(format!(
            "{} already exists",
            existing.display()
        )));
    }
    let manifest_path = directory.join(PREFERRED_MANIFEST_FILE);
    let source_path = directory.join("src").join("main.gold");
    if source_path.exists() {
        return Err(MeltError::Io(format!(
            "{} already exists",
            source_path.display()
        )));
    }
    let name = directory
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("gold-project")
        .to_ascii_lowercase()
        .replace(' ', "-");
    let manifest = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nentry = \"src/main.gold\"\n\n[dependencies]\n"
    );
    fs::write(&manifest_path, manifest)?;
    if let Some(parent) = source_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &source_path,
        "def main():\n    print(\"Hello from Gold!\")\n",
    )?;
    let gitignore = directory.join(".gitignore");
    if !gitignore.exists() {
        fs::write(&gitignore, ".melt/\nforge_package/\n")?;
    }
    Ok(())
}

pub fn add_path_dependency(name: &str, dependency_path: &Path) -> Result<(), MeltError> {
    if !valid_identifier(name) {
        return Err(MeltError::Io(format!(
            "`{name}` is not a valid Gold package name; use letters, digits, and underscores"
        )));
    }
    if stdlib_native(name).is_some() {
        return Err(MeltError::Io(format!(
            "`{name}` is a built-in Gold package; import it directly without `melt add`"
        )));
    }
    let manifest_path = find_manifest(None).ok_or_else(|| {
        MeltError::Io("no melt.toml or Gold.toml found; run `melt init` first".to_owned())
    })?;
    let absolute_dependency = if dependency_path.is_absolute() {
        dependency_path.to_path_buf()
    } else {
        std::env::current_dir()?.join(dependency_path)
    };
    // std::path::absolute avoids the \\?\ verbatim prefix that
    // canonicalize produces on Windows, keeping stored paths readable.
    let absolute_dependency = std::path::absolute(&absolute_dependency).map_err(|error| {
        MeltError::Io(format!(
            "could not resolve dependency {}: {error}",
            dependency_path.display()
        ))
    })?;
    let package_entry_path = package_entry(&absolute_dependency).map_err(MeltError::Io)?;
    if package_entry_path.extension().and_then(|e| e.to_str()) != Some("rs") {
        validate_source_extension(&package_entry_path)?;
    }
    let text = fs::read_to_string(&manifest_path)?;
    let mut value: toml::Value = text.parse().map_err(|error| {
        MeltError::Io(format!(
            "invalid Gold manifest {}: {error}",
            manifest_path.display()
        ))
    })?;
    let root = manifest_path.parent().unwrap_or_else(|| Path::new("."));
    let stored_path = relative_path(root, &absolute_dependency);
    let mut specification = toml::map::Map::new();
    specification.insert("path".to_owned(), toml::Value::String(stored_path));
    let dependencies = value
        .as_table_mut()
        .expect("TOML root is a table")
        .entry("dependencies")
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
        .as_table_mut()
        .ok_or_else(|| MeltError::Io("[dependencies] must be a TOML table".to_owned()))?;
    dependencies.insert(name.to_owned(), toml::Value::Table(specification));
    fs::write(
        &manifest_path,
        toml::to_string_pretty(&value)
            .map_err(|error| MeltError::Io(format!("could not write Gold manifest: {error}")))?,
    )?;
    Ok(())
}

/// The `package.version` declared by the package rooted at `root`.
pub fn package_version(root: &Path) -> Result<String, MeltError> {
    let manifest_path = manifest_in_dir(root).ok_or_else(|| {
        MeltError::Io(format!(
            "package manifest not found (expected melt.toml or Gold.toml) in {}",
            root.display()
        ))
    })?;
    Ok(read_manifest(&manifest_path)?.version)
}

/// Record a registry version dependency in the nearest manifest, e.g.
/// `window = { version = "0.1.0" }`, resolved from `forge_package/window`.
pub fn add_version_dependency(name: &str, version: &str) -> Result<(), MeltError> {
    if !valid_identifier(name) {
        return Err(MeltError::Io(format!(
            "`{name}` is not a valid Gold package name; use letters, digits, and underscores"
        )));
    }
    let manifest_path = find_manifest(None).ok_or_else(|| {
        MeltError::Io("no melt.toml or Gold.toml found; run `melt init` first".to_owned())
    })?;
    let text = fs::read_to_string(&manifest_path)?;
    let mut value: toml::Value = text.parse().map_err(|error| {
        MeltError::Io(format!(
            "invalid Gold manifest {}: {error}",
            manifest_path.display()
        ))
    })?;
    let mut specification = toml::map::Map::new();
    specification.insert(
        "version".to_owned(),
        toml::Value::String(version.to_owned()),
    );
    let dependencies = value
        .as_table_mut()
        .expect("TOML root is a table")
        .entry("dependencies")
        .or_insert_with(|| toml::Value::Table(toml::map::Map::new()))
        .as_table_mut()
        .ok_or_else(|| MeltError::Io("[dependencies] must be a TOML table".to_owned()))?;
    dependencies.insert(name.to_owned(), toml::Value::Table(specification));
    fs::write(
        &manifest_path,
        toml::to_string_pretty(&value)
            .map_err(|error| MeltError::Io(format!("could not write Gold manifest: {error}")))?,
    )?;
    Ok(())
}

/// Remove a path dependency from the nearest manifest. The dependency's
/// files are left in place; only the manifest entry is dropped.
pub fn remove_path_dependency(name: &str) -> Result<(), MeltError> {
    let manifest_path = find_manifest(None).ok_or_else(|| {
        MeltError::Io("no melt.toml or Gold.toml found; run `melt init` first".to_owned())
    })?;
    let text = fs::read_to_string(&manifest_path)?;
    let mut value: toml::Value = text.parse().map_err(|error| {
        MeltError::Io(format!(
            "invalid Gold manifest {}: {error}",
            manifest_path.display()
        ))
    })?;
    let removed = value
        .get_mut("dependencies")
        .and_then(toml::Value::as_table_mut)
        .is_some_and(|dependencies| dependencies.remove(name).is_some());
    if !removed {
        return Err(MeltError::Io(format!(
            "no dependency named `{name}` in {}",
            manifest_path.display()
        )));
    }
    fs::write(
        &manifest_path,
        toml::to_string_pretty(&value)
            .map_err(|error| MeltError::Io(format!("could not write Gold manifest: {error}")))?,
    )?;
    Ok(())
}

fn relative_path(from: &Path, to: &Path) -> String {
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut result = PathBuf::new();
    for _ in common..from.len() {
        result.push("..");
    }
    for component in &to[common..] {
        result.push(component.as_os_str());
    }
    result.to_string_lossy().replace('\\', "/")
}

fn valid_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

fn render_from_sources(sources: &[SourceFile], diagnostic: Diagnostic) -> MeltError {
    diagnostics::render_source_files(sources, diagnostic)
}

pub fn render_diagnostic(sources: &[SourceFile], diagnostic: Diagnostic) -> MeltError {
    render_from_sources(sources, diagnostic)
}
