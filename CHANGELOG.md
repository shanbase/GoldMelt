# Changelog

## 0.5.0

- Melt and Forge are now version 0.5.0 (the `melt` crate version; installer and VS Code extension versions are unchanged).
- `melt build`/`run`/`check` resolve explicit source paths locally when the exact path is missing: extensionless names gain `.gold`/`.gld`, and files are looked up under `gold/`, `src/`, and `examples/` next to the given directory and relative to the current directory (for example `BenchTest/mandel.gold` finds `BenchTest/gold/mandel.gold`). Existing paths are never diverted, and a miss still names the typed path in the diagnostic.
- Memory-safety hardening: `[str]` index assignment now evaluates the RHS before dropping the old element (self-assignment and compound assignment on the same element are safe); `to_i64` saturates instead of invoking undefined float-to-int behavior (NaN → 0); `chr` maps surrogate code points to U+FFFD so strings stay valid UTF-8; printing an array or `unit` is now rejected during `melt check` (E0308/E0301) instead of failing code generation.
- Friendly syntax (backward compatible): `int`/`float`/`string` are aliases for `i64`/`f64`/`str` (including in `[int]`-style arrays), statement `print` accepts multiple space-separated arguments (`print("sum", total, 2.5)`), and `for v in a..=b:` iterates inclusively.
- Internal refactor: the `melt` CLI now lives in `cli.rs` and Forge in `forge/` (`mod`/`install`/`registry`/`lock`), with the binaries as thin shims. No behavior or output changes.
- Versioned build output: artifacts now land in `.melt/build/<name>-<version>/` (just `<name>` without a manifest version, or the source stem for standalone files; `-o` still overrides). Bumping `package.version` builds into a fresh folder and leaves previous builds untouched; `melt clean` still removes all of `.melt/build/` and preserves other `.melt/` state.
- Language additions (backward compatible): bitwise operators `& | ^ ~ << >>` on `i64` (E0236 for other operand types; `>>` is arithmetic/sign-extending), hex integer literals (`0xFF`, underscores allowed), leading-dot floats (`.5`), string ordering with `< <= > >=` (E0237 for invalid operands), and the `arg_count()` / `arg_at(i)` / `exit(code)` builtins — arguments passed after `--` to `melt run` are now readable by the program.
- Package additions (new names only; legacy `g*` sets unchanged): `math.lerp_i64/median_i64/product_i64/product_f64/dot3/length3`, `text.reversed/title_case/word_count`, `file.list_names/file_size/delete_file/copy_file/make_dirs`, `time.sleep_ms/wall_seconds/iso_date_from_unix/iso_time_from_unix`, `term.color_text/red_text/green_text/yellow_text/blue_text/bold_text`, `nn.sigmoid_deriv/tanh_deriv/relu_deriv`, `json.count_keys/merge_objects`, `window.set_window_title/set_clipboard_text/get_clipboard_text`. Native packages move to 0.3.0 (`json` 0.5.0). Fixed a use-after-free in `file.read_lines`: the source text was dropped before the borrowed byte slice was consumed; it is now dropped after every line is copied out.
- New pure-Gold packages (0.1.0): `csv` (single-line CSV parse/join), `calendar` (Gregorian dates and day counts), `hash` (FNV-1a, djb2, CRC-32), and `fmt` (padding, thousands separators, human-readable byte sizes). Every package now ships a `README.md`, a beginner lesson under `learn/`, and a `doc/API.md` signature catalog (mirrored in the Forge registry, whose index versions were bumped to match).
- Editor support: LSP completion/hover/signature help for the new builtins, and VS Code grammar patterns for hex literals, leading-dot floats, and bitwise/shift operators. New `examples/operators.gold` and `examples/args_demo.gold`, plus lesson 8 (operators and arguments) in `docs/learn/`.
- Collections and interpolation: `for v in collection:` foreach over arrays and strings (E0238 otherwise), elementwise array equality `==`/`!=`, array concatenation with `+` (elements copied, `[str]` cloned), string interpolation (`"{expr}"` holes over `str`/`i64`/`f64`/`bool`, E0239 otherwise; `{{` is a literal brace and a `{` that does not start a valid hole stays literal text, so JSON strings are unaffected), and `to_str` now accepts `bool`. New `examples/collections.gold` and lesson 9 in `docs/learn/`.
- More packages (0.1.0): `https` (HTTP(S) client over WinHTTP loaded at runtime; clean-failure stubs off Windows), `env` (variables, directories, platform), `url` (split URLs into parts, percent-encode/decode), and `base64` (RFC 4648 encode/decode + URL-safe variant) — each with `README.md`, `learn/`, and `doc/API.md`, mirrored in the Forge registry (sixteen hosted packages).
- Membership and array growth: `x in xs` / substring checks (E0240), `push_i64`/`push_f64`/`push_bool`/`push_str` and `pop_*` builtins returning new arrays; `https` now follows redirects (301/302/303/307/308, up to 5 hops).
- Five more packages (0.1.0): `path` (split/join paths), `args` (flag parsing over argv), `crypto` (SHA-256 hex of text and files), `toml` (flat-config subset reader), and `httpserver` (minimal HTTP/1.1 server on 127.0.0.1) — mirrored in the Forge registry (twenty-one hosted packages). The interpolation scanner is fuzz-covered (deterministic LCG test: lex/parse never panics).
- Maps: `{str: T}` literals, indexing (missing key yields the zero value), insertion with `m[k] = v`, `len(m)`, foreach over keys in insertion order, and `map_new_*`/`map_has_*`/`map_get_*`/`map_set_*`/`map_keys_*` builtins (E0241/E0243/E0244). Plus `split_str`/`join_str` builtins, `///` doc comments (shown in LSP hover; goto-definition now covers locals too), and `melt fmt` (canonical layout, `--check` mode, E0600 refusal for `#` comments).
- Three more packages (0.1.0): `process` (run programs, capture stdout/status, PATH lookup), `net` (TCP client), and `regex` (backtracking pattern engine); `crypto` gains `uuid_new()` — mirrored in the Forge registry (twenty-four hosted packages).

## 0.4.4

- Added `melt.toml` as the preferred project manifest (name, version, entry point, and dependencies in one place): `melt init` creates it, and discovery accepts it alongside legacy `Gold.toml` (`melt.toml` wins when both exist). Plain `melt build` in a project needs no source argument, while `melt build file.gold` keeps working.
- Build logging now speaks in Melt's own voice on stderr: a `[melt] <name> <version>` header, `gathering`/`compiling`/`checked`/`linking` phase lines, and `done in <seconds>s`. `-v` adds `[melt:debug]` phase timings (load/check/codegen/link), Clang version, and artifact paths; `-q` stays silent.
- Package additions (new package names only; legacy `g*` sets unchanged): `file.exists/count_lines/append_text`, `time.now_millis/elapsed_since`, `term.blank_lines/clear_screen`, `text.count_substr/replace_all/repeat`, `math.median_f64/variance_f64/stddev_f64/clamp_f64/gcd_i64/sign_i64`, `json.has/get_raw`, `nn.activation_name`.

## 0.4.3

- Added `melt lsp`, a stdio Language Server (completion, hover, definition, signature help, document symbols, diagnostics), and switched the VS Code extension to a `vscode-languageclient` client that launches it.
- Fixed GUI canvas rendering: the double-buffer bitmap is now created from a screen DC (it was monochrome, so fills dithered and text vanished), canvas text draws with an explicit length, and `present` invalidates the window so updates appear while focused.
- Added `window.open_file_dialog` and `window.save_file_dialog` (native Explorer dialogs; window package 0.2.0) and linked `comdlg32` on Windows.
- `melt clean` now removes only `.melt/build/`, preserving other state under `.melt/`. Build artifacts always live in `.melt/build/`.

## 0.4.2

- Put the GoldMelt install directory first on the user's `PATH`, so it wins over older Melt copies.

## 0.4.1

- The Windows setup now offers LLVM 23.1.7 installation by default, verifies the official MSI with SHA-256, and prompts for elevation only to run LLVM's installer.
- The setup detects an existing Clang installation and omits the LLVM download task when available.

## 0.4.0

- Added Python-style `def` declarations and `True`/`False` literals while keeping `fn`, `true`, and `false` compatible.
- Made `and` and `or` short-circuit so the right side runs only when needed.
- Added `melt add PATH [--as NAME]` for simpler local package setup; the explicit `NAME --path PATH` form still works.
- Added `forge install --user` and related commands for packages shared from an optional per-user package store.
- Added local VS Code completions, hover and signature help, go-to-definition, document symbols, and Melt diagnostics.
- Added Windows packaging for Melt, Forge, and the VS Code extension, with setup, portable, and checksum release assets.
- Updated Gold examples and guides to use the new readable syntax and package workflow.
