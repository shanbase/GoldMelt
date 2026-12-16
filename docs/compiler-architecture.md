# Melt compiler architecture

Melt is a Rust ahead-of-time compiler with no LLVM library dependency: the
frontend lowers a checked, flat AST to textual LLVM IR (opaque pointers,
Clang 16+), and Clang links that IR with small C runtime files and any
native Rust static libraries into a standalone executable.

## Pipeline

1. **Load** (`project.rs::load_program`) — discover the manifest
   (`melt.toml`, else legacy `Gold.toml`), resolve imports in dependency
   order, lex/parse every module, and merge them into one flat program.
   Gold functions from non-root modules are renamed `melt_mod<N>__<fn>`;
   qualified calls (`pkg.fn(...)`) are rewritten to those flat names (this
   rewriting recurses over every node that can contain a call). Native
   packages become signature-only declarations linked to
   `{import}__{fn}` symbols built by `rustc`/`cargo`. Only imported
   packages compile.
2. **Check** (`semantic.rs::check`) — name resolution, exact type checking
   (no implicit conversions), and ownership: move/borrow tracking for
   managed values across branches and loop iterations. Fail-fast: the
   first diagnostic (code + span + help) stops the compile.
3. **Emit** (`codegen.rs::emit`) — textual LLVM IR: per-function slots for
   locals (types collected by walking the body; unannotated `let` types are
   inferred, defaulting to `i64`), explicit drops at scope exits and on
   moves, bounds-checked indexing via traps, short-circuit `and`/`or`
   branch lowering, and dispatch for builtins/intrinsics to runtime calls.
4. **Link** (`cli.rs::compile`) — write IR and the embedded runtime C
   files (`memory.c`, `platform.c`, `gui.c`, with per-program filenames so
   concurrent compiles in one build folder don't race), build native
   packages (reusing unchanged ones), and invoke Clang.

`melt check` stops after step 2. `melt run` shares steps 1–4 with
`melt build`, then executes the result, forwarding `--` arguments and
propagating the child's exit code.

## Modules

| File | Role |
| --- | --- |
| `lexer.rs` (392) | Indentation tokens (Indent/Dedent/Newline), literals, keywords (`def`/`fn`, `True`/`true`, …), `..`/`..=` range tokens, strict string escapes (E0007) |
| `ast.rs` (183) | `Program`, `Function` (`native: bool` = signature-only), 9 `Type` variants (no nested arrays), 11 statement kinds (`Print` holds one or more arguments; `ForRange` carries an `inclusive` flag), 10 expression kinds; callees are flat strings |
| `parser.rs` (564) | Recursive descent/Pratt; desugars `elif` to nested `if`, compound assignment to binary+assign, `print(...)` with one or more arguments to a Print statement; `int`/`float`/`string` parse as the `i64`/`f64`/`str` types |
| `semantic.rs` (1070) | `check` + `expression_type` with consume/borrow positions; builtin dispatch table (45 reserved names) |
| `codegen.rs` (1815) | IR emission; duplicated builtin tables with semantic (`new_array_type`, math helpers) — change both together; `collect_local_types`/`infer_expression` must cover new nodes or slots silently default to `i64` |
| `project.rs` (1310) | Manifest discovery (`melt.toml` preferred, `Gold.toml` legacy), import resolution, symbol rewriting, `stdlib_native()` embedded registry, init/add, diagnostic rendering over multiple source files |
| `diagnostics.rs` (75) | `Diagnostic{code,message,span,help}`, `MeltError::{Io,Backend,Child}`, source-line renderer |
| `intrinsics.rs` (188) | The 23-entry `__gold_gui_*`/`__gold_sleep_ms` table shared by semantic + codegen (file/time/rand/math/dialog builtins are hard-coded specials in both files, not table entries) |
| `toolchain.rs` (463) | Clang/rustc/cargo discovery (`MELT_CLANG`/`MELT_RUSTC`, PATH, known locations, package-manager install fallback) and native package builds with freshness caching |
| `lsp.rs` (546) | Stdio language server: completion, hover, definition, signature help, document symbols, full-sync diagnostics |
| `cli.rs` (519) | The `melt` CLI (`build/check/run/init/add/clean/lsp`), Melt-voice `[melt]` build logging, and the link command (`-luser32 -lgdi32 -lcomdlg32` on Windows); `pub fn main() -> ExitCode` is the entry point |
| `main.rs` (3) | Binary shim: `fn main()` delegates to `melt::cli::main()` |
| `forge/mod.rs` (168) | The Forge package manager CLI (`install/add/remove/list/info/search/update/registry`); `pub fn run() -> ExitCode` is the entry point |
| `forge/install.rs` (500) | Forge operations plus the recursive `InstallState` installer (registry/path/git sources, dependency copying, checksum-verified reuse) |
| `forge/registry.rs` (187) | Registry index fetch into a temp directory, per-package entry parsing, version resolution, `git clone` helper |
| `forge/lock.rs` (269) | `forge.lock` entries (read/write) and the package SHA-256 checksum |
| `bin/forge.rs` (3) | Binary shim: `fn main()` delegates to `melt::forge::run()` |

## Runtime C

Linked into every executable from `compiler/src/runtime/`:

- **`memory.c`** — managed values: `__gold_str_alloc` (16-byte magic header,
  so static literals are never freed), `__gold_clone`, `__gold_drop`
  (kind-tagged, exactly-once), `__gold_array_new`. Array layout is
  `[i64 count][ptr data][elements]` with a 16-byte header.
- **`platform.c`** — file I/O, deterministic xorshift RNG, libm wrappers,
  string helpers (`chr`, `substr`, number formatting), binary `[f64]`
  checkpoint I/O, stdin line reading.
- **`gui.c`** — Win32 windows/canvas/widgets (double-buffered bitmap,
  child controls, Explorer file dialogs via comdlg32) with a portable stub
  section for other platforms. Three implementation details worth knowing:
  the back-buffer bitmap must be created from a **screen DC** (creating it
  from the memory DC yields a 1-bit bitmap — fills dither and ClearType
  text vanishes); `ExtTextOutW` needs an explicit character count (`-1`
  draws nothing); and `present` must `InvalidateRect` after its BitBlt or
  DWM never recomposes the canvas while the window is focused.

## Layout guarantees

- Artifacts always live in `<project>/.melt/build/<name>-<version>/` (or
  `./.melt/build/<stem>/` for a standalone file): executable, `<stem>.ll`,
  runtime copies, `native/<pkg>/` libraries. `.melt/` itself is Melt's
  state root; `melt clean` removes only `.melt/build/` (all versions).
- Diagnostics are rendered with the originating file's text (multi-file
  spans via `source_id`), canonically `error[Exxxx]: msg`, `--> path:l:c`,
  source line, caret, help.
- Cross-compilation, target selection, and object caching beyond native
  package reuse remain future work.
