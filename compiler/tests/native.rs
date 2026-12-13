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
    compile_and_run("examples/hello.gld", "Welcome to Gold 🌟\n");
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
        "Gold package demo\nstrings can be compared\n0\n12\n5\n32\n8\n9\n3\n2\n14\n6\ncounting with a half-open range:\n1\n2\n3\n",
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
fn forge_add_vendors_a_package_and_melt_runs_it() {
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
    assert!(dir.join("vendor/localmath/src/lib.gold").is_file());
    let manifest = fs::read_to_string(dir.join("Gold.toml")).unwrap();
    assert!(manifest.contains("vendor/localmath"), "{manifest}");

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
