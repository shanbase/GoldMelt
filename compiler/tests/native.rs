use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
#[cfg(not(windows))]
use std::{io::Write, process::Stdio};

fn workspace() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn temporary_dir() -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("melt-test-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn compile_and_run(example: &str, expected: &str) {
    let root = workspace();
    let dir = temporary_dir();
    let executable = dir.join(if cfg!(windows) {
        "gold-program.exe"
    } else {
        "gold-program"
    });
    let compiler = env!("CARGO_BIN_EXE_melt");
    let build = Command::new(compiler)
        .current_dir(&root)
        .args([
            "build",
            root.join(example).to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "compiler failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, expected);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiles_and_runs_hello_as_a_native_program() {
    compile_and_run("examples/hello.gold", "Welcome to Gold 🌟\n");
}

#[test]
fn compiles_calls_and_arithmetic_as_a_native_program() {
    compile_and_run("examples/arithmetic.gld", "30\n6\n");
}

#[test]
fn compiles_and_runs_a_mutating_loop() {
    compile_and_run("examples/countdown.gld", "3\n2\n1\n");
}

#[test]
fn compiles_conditionals_and_returns_from_both_branches() {
    compile_and_run("examples/branches.gld", "8\nlarger\n");
}

#[test]
fn compiles_gold_extension_ranges_strings_and_standard_packages() {
    compile_and_run(
        "examples/expanded.gold",
        "boolean expressions short-circuit\nGold package demo\nstrings can be compared\n0\n12\n5\n32\n8\n9\n3\n2\n14\n6\ncounting with a half-open range:\n1\n2\n3\n",
    );
}

#[test]
fn compiles_and_links_the_native_window_package() {
    let root = workspace();
    let dir = temporary_dir();
    let executable = dir.join(if cfg!(windows) {
        "window-link.exe"
    } else {
        "window-link"
    });
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&root)
        .args([
            "build",
            root.join("examples/window_link.gold").to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "window package did not link: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(windows))]
#[test]
fn window_package_uses_an_interactive_terminal_fallback() {
    let root = workspace();
    let dir = temporary_dir();
    let executable = dir.join("window-cli");
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&root)
        .args([
            "build",
            root.join("examples/window.gold").to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "window package failed to build: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let mut child = Command::new(&executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"y\n").unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8(result.stdout).unwrap(),
        "Gold: The window package is ready.\nConfirm: Continue with the example? [y/N] yes\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiles_and_runs_the_json_demo() {
    compile_and_run(
        "examples/json_demo.gold",
        "1\n{\n  \"users\": [\n    {\n      \"name\": \"Ada\",\n      \"age\": 36,\n      \"admin\": true\n    },\n    {\n      \"name\": \"Grace\",\n      \"age\": 85,\n      \"admin\": false\n    }\n  ],\n  \"total\": 2\n}\nGrace\n36\n1\narray\n2\n-1\nname,age,admin\n{\"owner\":\"shan\",\"tags\":[\"gold\",\"native\"]}\n\"say \\\"hi\\\"\"\n0\n",
    );
}

#[test]
fn compiles_a_local_external_gold_package_dependency() {
    compile_and_run("examples/packaged/src/main.gold", "144\n32\n");
}

#[test]
fn initializes_a_project_adds_a_package_and_runs_its_entry_point() {
    let root = workspace();
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");
    let init = Command::new(compiler)
        .args(["init", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );

    let add = Command::new(compiler)
        .current_dir(&dir)
        .args([
            "add",
            "localmath",
            "--path",
            root.join("examples/localmath").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        add.status.success(),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );
    fs::write(
        dir.join("src/main.gold"),
        "import localmath\n\nfn main():\n    print(localmath.double_square(6))\n",
    )
    .unwrap();

    let run = Command::new(compiler)
        .current_dir(&dir)
        .arg("run")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert!(stdout.ends_with("72\n"), "{stdout}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn forge_add_installs_into_forge_package_and_melt_runs_it() {
    let root = workspace();
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");
    let forge = env!("CARGO_BIN_EXE_forge");
    let init = Command::new(compiler)
        .args(["init", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(init.status.success());

    fs::write(
        dir.join("src/main.gold"),
        "import localmath\n\nfn main():\n    print(localmath.double_square(5))\n",
    )
    .unwrap();
    let add = Command::new(forge)
        .current_dir(&dir)
        .args([
            "add",
            "localmath",
            "--path",
            root.join("examples/localmath").to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        add.status.success(),
        "forge add failed: {}",
        String::from_utf8_lossy(&add.stderr)
    );
    assert!(dir.join("forge_package/localmath/src/lib.gold").is_file());
    let manifest = fs::read_to_string(dir.join("melt.toml")).unwrap();
    assert!(manifest.contains("version = \"0.1.0\""), "{manifest}");
    let lock = fs::read_to_string(dir.join("forge.lock")).unwrap();
    assert!(lock.contains("name = \"localmath\""), "{lock}");
    assert!(lock.contains("checksum = \""), "{lock}");

    let run = Command::new(compiler)
        .current_dir(&dir)
        .arg("run")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert!(stdout.ends_with("50\n"), "{stdout}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn melt_run_executes_a_built_native_binary_instead_of_reading_it_as_source() {
    let dir = temporary_dir();
    let source = dir.join("binary-run.gold");
    let executable = dir.join(if cfg!(windows) {
        "binary-run.exe"
    } else {
        "binary-run"
    });
    fs::write(&source, "fn main():\n    print(\"native run works\")\n").unwrap();
    let compiler = env!("CARGO_BIN_EXE_melt");
    let build = Command::new(compiler)
        .args([
            "build",
            source.to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let run = Command::new(compiler)
        .args(["run", executable.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
        "native run works\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn melt_run_forwards_arguments_after_double_dash() {
    // The inner melt binary has no .gold/.gld extension, so the outer melt
    // executes it as an existing program. `--version` after `--` must reach
    // the inner melt, which prints `melt <version>`.
    let compiler = env!("CARGO_BIN_EXE_melt");
    let run = Command::new(compiler)
        .args(["run", compiler, "--", "--version"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert!(stdout.contains("melt "), "{stdout}");
}

#[test]
fn melt_run_propagates_the_child_exit_code() {
    // The inner melt rejects the unknown flag itself; clap exits with
    // status 2 (observed directly from the binary), and the outer melt
    // must propagate that exact code instead of its generic failure code.
    let compiler = env!("CARGO_BIN_EXE_melt");
    let run = Command::new(compiler)
        .args(["run", compiler, "--", "--definitely-not-a-flag"])
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(2));
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert!(stderr.contains("[melt] running "), "{stderr}");
    assert!(stderr.contains("exited with status 2"), "{stderr}");
}

#[test]
fn rebuild_reuses_an_unchanged_native_package_library() {
    let root = workspace();
    let examples = root.join("examples");
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");
    // Building from examples/ puts artifacts in
    // examples/.melt/build/window_link/ (no manifest is found above
    // examples/, so the source stem names the folder), which no other
    // test uses.
    let library = examples
        .join(".melt/build/window_link/native/window")
        .join(if cfg!(windows) {
            "window.lib"
        } else {
            "libwindow.a"
        });
    let mut mtimes = Vec::new();
    for name in [
        if cfg!(windows) {
            "window-cache-first.exe"
        } else {
            "window-cache-first"
        },
        if cfg!(windows) {
            "window-cache-second.exe"
        } else {
            "window-cache-second"
        },
    ] {
        let executable = dir.join(name);
        let build = Command::new(compiler)
            .current_dir(&examples)
            .args([
                "build",
                examples.join("window_link.gold").to_str().unwrap(),
                "-o",
                executable.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "window package did not link: {}\n{}",
            String::from_utf8_lossy(&build.stdout),
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(
            library.is_file(),
            "expected cached native library at {}",
            library.display()
        );
        mtimes.push(fs::metadata(&library).unwrap().modified().unwrap());
    }
    assert_eq!(
        mtimes[0],
        mtimes[1],
        "native library {} was rebuilt although its inputs did not change",
        library.display()
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn array_indexing_traps_out_of_bounds_access() {
    let dir = temporary_dir();
    let source = dir.join("bounds.gold");
    fs::write(
        &source,
        "fn main():\n    values: [i64] = [7]\n    print(values[1])\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_melt"))
        .arg("run")
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        !run.status.success(),
        "out-of-bounds access unexpectedly ran"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiles_and_runs_the_ownership_example() {
    compile_and_run(
        "examples/ownership.gold",
        "gold\ngold\ngold\nabgold\n3\n3\n3\n4\n3\nhi!\none\nTWO\none\none\niterx\niterx\niterx\n",
    );
}

#[test]
fn compiles_and_runs_break_and_continue_in_nested_loops() {
    compile_and_run(
        "examples/break_continue.gold",
        "1\n2\n4\n0\n1\n3\n1\n3\n1\n3\n1\n3\n",
    );
}

#[test]
fn compiles_and_runs_dynamic_arrays_strings_and_randomness() {
    compile_and_run(
        "examples/dynamic.gold",
        "9\n4\nsecond\n4\n77\nelt\n!\n2024\n1.5\n1\n1\n2\nADA\npadded\n1\n",
    );
}

#[test]
fn compiles_and_runs_the_regression_training_example() {
    // Floating-point results can differ in the last digit across clang
    // versions/platforms, so assert the program runs and learns rather
    // than matching exact output.
    let root = workspace();
    let dir = temporary_dir();
    let executable = dir.join(if cfg!(windows) {
        "regression.exe"
    } else {
        "regression"
    });
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&root)
        .args([
            "build",
            root.join("examples/regression.gold").to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "regression example failed to build: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap();
    let values: Vec<f64> = stdout
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect();
    assert_eq!(values.len(), 3, "{stdout}");
    // The true model is y = 3x + 7; a trained network should land near it.
    assert!((values[0] - 3.0).abs() < 0.5, "weight off: {stdout}");
    assert!((values[1] - 7.0).abs() < 2.0, "bias off: {stdout}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn compiles_and_runs_the_xor_neural_network_example() {
    let root = workspace();
    let dir = temporary_dir();
    let executable = dir.join(if cfg!(windows) { "xor.exe" } else { "xor" });
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&root)
        .args([
            "build",
            root.join("examples/xor.gold").to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "xor example failed to build: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap();
    assert!(stdout.contains("4/4 correct"), "{stdout}");
    assert!(stdout.contains("XOR learned:"), "{stdout}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_use_of_a_moved_value() {
    let dir = temporary_dir();
    let source = dir.join("moved.gold");
    fs::write(
        &source,
        "fn main():\n    s: str = \"x\"\n    t: str = s\n    print(s)\n",
    )
    .unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["check", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(diagnostic.contains("use of moved value"), "{diagnostic}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn memory_safety_example_rejects_use_after_move() {
    let root = workspace();
    let result = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&root)
        .args([
            "check",
            root.join("examples/memorysafety/use_after_move.gold")
                .to_str()
                .unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(diagnostic.contains("use of moved value"), "{diagnostic}");
    assert!(diagnostic.contains("E0230"), "{diagnostic}");
}

#[test]
fn memory_safety_example_compiles_and_runs_safe_ownership() {
    compile_and_run(
        "examples/memorysafety/safe_ownership.gold",
        "gold\ngold\ngold!\n",
    );
}

#[test]
fn rejects_break_outside_a_loop() {
    let dir = temporary_dir();
    let source = dir.join("broken.gold");
    fs::write(&source, "fn main():\n    break\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["check", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(
        diagnostic.contains("only valid inside a loop"),
        "{diagnostic}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_files_read_as_empty_strings() {
    // Regression: __gold_read_file used to return an unterminated buffer
    // for missing files, so len() read heap garbage and read_lines could
    // trap. A missing file must behave exactly like an empty file.
    let dir = temporary_dir();
    let source = dir.join("missing.gold");
    fs::write(
        &source,
        "fn main():\n    text: str = read_file(\"definitely/not/here.txt\")\n    print(len(text))\n    lines: [str] = new_str(0)\n    print(len(read_file(\"also/missing.txt\")))\n",
    )
    .unwrap();
    let executable = dir.join(if cfg!(windows) {
        "missing.exe"
    } else {
        "missing"
    });
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args([
            "build",
            "--release",
            source.to_str().unwrap(),
            "-o",
            executable.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "0\n0\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn reports_type_errors_with_source_context() {
    let dir = temporary_dir();
    let source = dir.join("invalid.gld");
    fs::write(&source, "fn main():\n    count: i64 = \"oops\"\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["check", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(diagnostic.contains("type mismatch"), "{diagnostic}");
    assert!(diagnostic.contains("invalid.gld:2:18"), "{diagnostic}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn syntax_elif_compound_assignment_and_numeric_literals() {
    let dir = temporary_dir();
    let source = dir.join("syntax.gold");
    fs::write(
        &source,
        "fn grade(score: i64) -> str:\n    if score >= 90:\n        return \"A\"\n    elif score >= 50:\n        return \"B\"\n    else:\n        return \"C\"\n\nfn main():\n    total: i64 = 1_000\n    total += 250\n    total -= 50\n    print(total)\n    print(grade(75))\n    values: [i64] = [10, 20]\n    values[1] += 5\n    print(values[1])\n    print(1.5e2)\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["run", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "1200\nB\n25\n150\n");
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert!(stderr.contains("[melt] compiling syntax"), "{stderr}");
    assert!(stderr.contains("[melt] done in"), "{stderr}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn init_creates_melt_toml_no_arg_build_and_clean() {
    let base = temporary_dir();
    let dir = base.join("hello-app");
    let compiler = env!("CARGO_BIN_EXE_melt");
    let init = Command::new(compiler)
        .args(["init", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );
    assert!(dir.join("melt.toml").is_file(), "melt.toml should exist");
    assert!(
        !dir.join("Gold.toml").exists(),
        "Gold.toml should not be created by init"
    );

    let build = Command::new(compiler)
        .current_dir(&dir)
        .args(["build"])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(
        build.stdout.is_empty(),
        "build logging must stay off stdout: {}",
        String::from_utf8_lossy(&build.stdout)
    );
    let stderr = String::from_utf8_lossy(&build.stderr).into_owned();
    assert!(stderr.contains("[melt] done in"), "{stderr}");
    let artifact = dir
        .join(".melt/build/hello-app-0.1.0")
        .join(if cfg!(windows) { "main.exe" } else { "main" });
    assert!(
        artifact.is_file(),
        "missing artifact {}",
        artifact.display()
    );

    let clean = Command::new(compiler)
        .current_dir(&dir)
        .args(["clean"])
        .output()
        .unwrap();
    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(
        !dir.join(".melt/build").exists(),
        ".melt/build should be removed"
    );
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn rejects_unknown_string_escapes() {
    let dir = temporary_dir();
    let source = dir.join("escape.gold");
    fs::write(&source, "fn main():\n    print(\"bad\\q\")\n").unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["check", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(diagnostic.contains("unknown escape"), "{diagnostic}");
    fs::remove_dir_all(dir).unwrap();
}

/// Build a throwaway registry index git repo containing one entry that
/// points back at this repository's `examples/localmath` package.
fn local_registry(root: &std::path::Path) -> std::path::PathBuf {
    let registry = temporary_dir().join("registry");
    fs::create_dir_all(registry.join("packages")).unwrap();
    let entry = format!(
        "[package]\nname = \"localmath\"\nversion = \"0.1.0\"\nrepository = \"{}\"\nsubdir = \"examples/localmath\"\ndescription = \"Local test package\"\n",
        root.to_string_lossy().replace('\\', "/")
    );
    fs::write(registry.join("packages/localmath.toml"), entry).unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "-A"],
        vec![
            "-c",
            "user.name=Forge Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "index",
        ],
    ] {
        let status = Command::new("git")
            .current_dir(&registry)
            .args(&args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }
    registry
}

#[test]
fn forge_install_from_registry_then_missing_diagnostic_then_reinstall() {
    let root = workspace();
    let registry = local_registry(&root);
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");
    let forge = env!("CARGO_BIN_EXE_forge");
    let init = Command::new(compiler)
        .args(["init", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(init.status.success());
    fs::write(
        dir.join("src/main.gold"),
        "import localmath\n\nfn main():\n    print(localmath.double_square(6))\n",
    )
    .unwrap();

    let forge_in = |args: &[&str]| {
        Command::new(forge)
            .current_dir(&dir)
            .env("FORGE_REGISTRY_URL", registry.to_string_lossy().as_ref())
            .args(args)
            .output()
            .unwrap()
    };

    let install = forge_in(&["install", "localmath@0.1.0"]);
    assert!(
        install.status.success(),
        "forge install failed: {}",
        String::from_utf8_lossy(&install.stderr)
    );
    assert!(dir.join("forge_package/localmath/src/lib.gold").is_file());
    assert!(dir.join("forge.lock").is_file());

    let run = Command::new(compiler)
        .current_dir(&dir)
        .arg("run")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert!(stdout.ends_with("72\n"), "{stdout}");
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert!(stderr.contains("[melt] compiling localmath"), "{stderr}");

    // Declared in the manifest but deleted from forge_package/: the compiler
    // must say exactly what is missing and how to fix it.
    fs::remove_dir_all(dir.join("forge_package/localmath")).unwrap();
    let missing = Command::new(compiler)
        .current_dir(&dir)
        .arg("run")
        .output()
        .unwrap();
    assert!(!missing.status.success());
    let diagnostic = String::from_utf8(missing.stderr).unwrap();
    assert!(
        diagnostic.contains("forge install localmath"),
        "{diagnostic}"
    );
    assert!(diagnostic.contains("main.gold:1:"), "{diagnostic}");

    // Removing the package entirely also reports cleanly, and reinstalling
    // restores a working program.
    let remove = forge_in(&["remove", "localmath"]);
    assert!(
        remove.status.success(),
        "{}",
        String::from_utf8_lossy(&remove.stderr)
    );
    let reinstall = forge_in(&["install", "localmath"]);
    assert!(
        reinstall.status.success(),
        "{}",
        String::from_utf8_lossy(&reinstall.stderr)
    );
    let run = Command::new(compiler)
        .current_dir(&dir)
        .arg("run")
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert!(stdout.ends_with("72\n"), "{stdout}");

    fs::remove_dir_all(dir).unwrap();
    fs::remove_dir_all(registry.parent().unwrap()).unwrap();
}

#[test]
fn melt_build_uses_melt_build_dir_and_clean_preserves_other_state() {
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");
    let init = Command::new(compiler)
        .args(["init", dir.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );

    let build = Command::new(compiler)
        .current_dir(&dir)
        .arg("build")
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let exe_name = if cfg!(windows) { "main.exe" } else { "main" };
    let project = dir
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_ascii_lowercase()
        .replace(' ', "-");
    let v1_dir = dir.join(".melt/build").join(format!("{project}-0.1.0"));
    let built = v1_dir.join(exe_name);
    assert!(
        built.exists(),
        "expected build artifact at {}",
        built.display()
    );
    assert!(v1_dir.join("main.ll").exists());

    // Bumping the manifest version builds into a new folder and leaves the
    // previous version's artifacts in place.
    let manifest_path = dir.join("melt.toml");
    let manifest = fs::read_to_string(&manifest_path).unwrap();
    fs::write(&manifest_path, manifest.replace("0.1.0", "0.2.0")).unwrap();
    let build2 = Command::new(compiler)
        .current_dir(&dir)
        .arg("build")
        .output()
        .unwrap();
    assert!(
        build2.status.success(),
        "{}",
        String::from_utf8_lossy(&build2.stderr)
    );
    let v2_dir = dir.join(".melt/build").join(format!("{project}-0.2.0"));
    assert!(
        v2_dir.join(exe_name).exists(),
        "expected build artifact at {}",
        v2_dir.join(exe_name).display()
    );
    assert!(v2_dir.join("main.ll").exists());
    assert!(
        built.exists(),
        "previous version artifact should remain at {}",
        built.display()
    );

    fs::write(dir.join(".melt/state.txt"), "keep me").unwrap();
    let clean = Command::new(compiler)
        .current_dir(&dir)
        .arg("clean")
        .output()
        .unwrap();
    assert!(
        clean.status.success(),
        "{}",
        String::from_utf8_lossy(&clean.stderr)
    );
    assert!(!dir.join(".melt/build").exists());
    assert_eq!(
        fs::read_to_string(dir.join(".melt/state.txt")).unwrap(),
        "keep me"
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn melt_run_resolves_local_source_paths() {
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");
    fs::create_dir_all(dir.join("BenchTest/gold")).unwrap();
    fs::write(
        dir.join("BenchTest/gold/probe.gold"),
        "fn main():\n    print(\"found probe\")\n",
    )
    .unwrap();

    let run = Command::new(compiler)
        .current_dir(&dir)
        .args(["run", "BenchTest/probe.gold"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "found probe\n");
    let stderr = String::from_utf8(run.stderr).unwrap();
    assert!(
        stderr.contains("[melt] found") && stderr.contains("probe.gold"),
        "{stderr}"
    );

    fs::create_dir_all(dir.join("examples")).unwrap();
    fs::write(
        dir.join("examples/hello2.gold"),
        "fn main():\n    print(\"hi\")\n",
    )
    .unwrap();
    let run = Command::new(compiler)
        .current_dir(&dir)
        .args(["run", "hello2"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "hi\n");

    let missing = Command::new(compiler)
        .current_dir(&dir)
        .args(["run", "nope.gold"])
        .output()
        .unwrap();
    assert!(!missing.status.success());
    let diagnostic = String::from_utf8(missing.stderr).unwrap();
    assert!(diagnostic.contains("nope.gold"), "{diagnostic}");

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn str_array_index_assign_reads_rhs_before_dropping_old_element() {
    let dir = temporary_dir();
    let source = dir.join("main.gold");
    fs::write(
        &source,
        "fn main():\n    vals: [str] = [\"gold\", \"melt\"]\n    vals[0] = vals[0]\n    print(vals[0])\n    vals[0] += \"!\"\n    print(vals[0])\n    vals[1] = vals[0]\n    print(vals[1])\n    orig: [str] = [\"x\"]\n    copied: [str] = clone(orig)\n    piece: str = copied[0] + \"y\"\n    copied[0] = piece\n    print(orig[0])\n    print(copied[0])\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&dir)
        .args(["run", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "gold\ngold!\ngold!\nx\nxy\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn chr_and_to_i64_are_total_functions() {
    let dir = temporary_dir();
    let source = dir.join("main.gold");
    fs::write(
        &source,
        "fn main():\n    print(len(chr(55296)), len(chr(0 - 1)), len(chr(99999999)))\n    print(chr(65))\n    print(to_i64(1e30), to_i64(0.0 - 1e30), to_i64(0.0 / 0.0))\n    print(to_i64(2.9), to_i64(0.0 - 2.9))\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&dir)
        .args(["run", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(
        stdout,
        "3 3 3\nA\n9223372036854775807 -9223372036854775808 0\n2 -2\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn print_rejects_array_and_unit_at_check_time() {
    let dir = temporary_dir();
    let compiler = env!("CARGO_BIN_EXE_melt");

    let array_source = dir.join("array.gold");
    fs::write(&array_source, "fn main():\n    print([1, 2])\n").unwrap();
    let result = Command::new(compiler)
        .args(["check", array_source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(diagnostic.contains("E0308"), "{diagnostic}");
    assert!(diagnostic.contains("cannot print an array"), "{diagnostic}");

    let unit_source = dir.join("unit.gold");
    fs::write(
        &unit_source,
        "fn nothing():\n    x2: i64 = 1\n\nfn main():\n    print(nothing())\n",
    )
    .unwrap();
    let result = Command::new(compiler)
        .args(["check", unit_source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!result.status.success());
    let diagnostic = String::from_utf8(result.stderr).unwrap();
    assert!(diagnostic.contains("E0301"), "{diagnostic}");
    assert!(diagnostic.contains("cannot print a unit"), "{diagnostic}");

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn friendly_aliases_multiarg_print_and_inclusive_range() {
    let dir = temporary_dir();
    let source = dir.join("friendly.gold");
    fs::write(
        &source,
        "def add(a: int, b: int) -> int:\n    return a + b\n\ndef main():\n    total: int = 0\n    for i in 1..=4:\n        total += add(i, 3)\n    print(\"sum\", total, 2.5)\n    ratio: float = 0.5\n    label: string = \"ok\"\n    print(label, ratio, true)\n    print(total)\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["run", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "sum 22 2.5\nok 0.5 1\n22\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn array_type_aliases_string_and_int() {
    let dir = temporary_dir();
    let source = dir.join("aliases.gold");
    fs::write(
        &source,
        "def main():\n    names: [string] = [\"ada\", \"grace\"]\n    scores: [int] = [40, 2]\n    print(names[1], scores[0] + scores[1], len(names))\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_melt"))
        .args(["run", source.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "grace 42 2\n");
    fs::remove_dir_all(dir).unwrap();
}
