use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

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
