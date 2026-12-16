use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

fn temporary_dir() -> std::path::PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("melt-lang-test-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn build_source(dir: &std::path::Path, source: &str) -> std::path::PathBuf {
    let src = dir.join("main.gold");
    fs::write(&src, source).unwrap();
    let executable = dir.join(if cfg!(windows) {
        "gold-program.exe"
    } else {
        "gold-program"
    });
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(dir)
        .args([
            "build",
            src.to_str().unwrap(),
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
    executable
}

fn build_expect_error(source: &str, needle: &str) {
    let dir = temporary_dir();
    let src = dir.join("main.gold");
    fs::write(&src, source).unwrap();
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&dir)
        .args(["build", src.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        !build.status.success(),
        "build unexpectedly succeeded for source tested against {needle}"
    );
    let stderr = String::from_utf8_lossy(&build.stderr);
    assert!(
        stderr.contains(needle),
        "expected {needle} in diagnostics, got: {stderr}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bitwise_hex_leading_dot_and_string_ordering() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def main():\n    print(0xFF)\n    print(0x10_00)\n    print(1 | 2 & 0)\n    print(~0)\n    print(-8 >> 1)\n    print(1 << 10)\n    print(6 & 3 | 8 ^ 1)\n    print(.5 + .25)\n    print(\"apple\" < \"banana\")\n    print(\"abc\" <= \"abc\")\n    print(\"b\" > \"a\")\n    print(\"abc\" == \"abc\")\n    for i in 0..3:\n        print(i)\n    for j in 0..=1:\n        print(j)\n",
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(
        stdout,
        "255\n4096\n1\n-1\n-4\n1024\n11\n0.75\n1\n1\n1\n1\n0\n1\n2\n0\n1\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bitwise_operands_must_be_i64() {
    build_expect_error("def main():\n    print(1.5 & 2)\n", "E0236");
    build_expect_error("def main():\n    print(~\"a\")\n", "E0236");
}

#[test]
fn ordering_operands_are_checked() {
    build_expect_error("def main():\n    print(\"a\" < 1)\n", "E0237");
    build_expect_error("def main():\n    print(True < False)\n", "E0237");
}

#[test]
fn arg_at_arg_count_and_exit() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def main():\n    print(arg_count())\n    print(arg_at(1))\n    print(arg_at(2))\n    print(arg_at(9) == \"\")\n    exit(3)\n",
    );
    let run = Command::new(&executable)
        .args(["hello", "world"])
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(3));
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "3\nhello\nworld\n1\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn arrays_equality_concat_and_foreach() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def main():\n    let a: [i64] = [1, 2, 3]\n    let b: [i64] = [1, 2, 3]\n    print(a == b)\n    print(a != [1, 2])\n    let c: [i64] = a + [4, 5]\n    print(len(c))\n    print(c[3])\n    for x in c:\n        print(x)\n    for ch in \"hi\":\n        print(ch)\n    let words: [str] = [\"one\", \"two\"]\n    for w in words:\n        print(w)\n    print(words == [\"one\", \"two\"])\n    print(words + [\"three\"] == [\"one\", \"two\", \"three\"])\n",
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(
        stdout,
        "1\n1\n5\n4\n1\n2\n3\n4\n5\n104\n105\none\ntwo\n1\n1\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn foreach_break_continue_and_accumulate() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def main():\n    let total: i64 = 0\n    for x in [1, 2, 3, 4]:\n        if x == 3:\n            continue\n        total += x\n    print(total)\n    for w in [\"a\", \"b\", \"c\"]:\n        if w == \"b\":\n            break\n        print(w)\n",
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "7\na\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn string_interpolation() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        r#"def greet(amt: i64) -> str:
    return "inner {amt}"

def main():
    let name: str = "Shan"
    let coins: i64 = 42
    print("hello {name}, you have {coins} coins")
    print("sum={coins + 8} ok={coins > 10}")
    print("{{literal}")
    print("nested {greet(coins)} done")
    print("{name} {.5} {True}")
    print("{\"a\":1}")
    print("{not json")
"#,
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(
        stdout,
        "hello Shan, you have 42 coins\nsum=50 ok=true\n{literal}\nnested inner 42 done\nShan 0.5 true\n{\"a\":1}\n{not json\n",
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn to_str_accepts_bool() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def main():\n    print(to_str(True))\n    print(to_str(1 < 2))\n    print(to_str(False))\n",
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "true\ntrue\nfalse\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn foreach_requires_an_iterable() {
    build_expect_error("def main():\n    for x in 5:\n        print(x)\n", "E0238");
}

#[test]
fn interpolation_rejects_arrays() {
    build_expect_error(
        "def main():\n    let xs: [i64] = [1, 2]\n    print(\"{xs}\")\n",
        "E0239",
    );
}

#[test]
fn in_operator_and_push_pop() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        r#"def main():
    let xs: [i64] = [10, 20, 30]
    print(20 in xs)
    print(99 in xs)
    print("melt" in ["gold", "melt"])
    print("ell" in "hello")
    let ys: [i64] = push_i64(xs, 40)
    print(len(ys))
    print(ys[3])
    print(len(xs))
    let zs: [i64] = pop_i64(ys)
    print(zs[2])
    let ws: [str] = push_str(["a"], "b")
    print(ws[1])
    print(len(pop_str(ws)))
    let fs: [f64] = push_f64([1.5], 2.5)
    print(2.5 in fs)
    print(len(pop_i64(pop_i64(pop_i64(zs)))))
"#,
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "1\n0\n1\n1\n4\n40\n3\n30\nb\n1\n1\n0\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn in_operator_and_push_pop_errors() {
    build_expect_error("def main():\n    print(1 in \"text\")\n", "E0240");
    build_expect_error("def main():\n    print(push_i64([1], \"x\"))\n", "E0214");
    build_expect_error("def main():\n    print(pop_i64())\n", "E0227");
    build_expect_error("def main():\n    print(push_str([\"a\"], 1))\n", "E0214");
}

#[test]
fn interpolation_scanner_never_panics() {
    // Deterministic LCG fuzz over string-literal contents: lexing and
    // parsing must always terminate with Ok or a diagnostic, never panic.
    // (Package name: the crate is `melt`; integration tests link it as such.)
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let alphabet: &[u8] = b"{}ab12 \"\\()+/.x";
    for _case in 0..400 {
        let mut content = String::new();
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let len = ((state >> 33) % 48) as usize;
        for _ in 0..len {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let b = alphabet[((state >> 33) as usize) % alphabet.len()];
            content.push(b as char);
        }
        let source = format!("def main():\n    print(\"{content}\")\n");
        if let Ok(tokens) = melt::lexer::lex_with_source_id(&source, 0) {
            let _ = melt::parser::parse(tokens);
        }
    }
}

#[test]
fn array_equality_requires_matching_types() {
    build_expect_error("def main():\n    print([1] == [\"a\"])\n", "E0211");
}

#[test]
fn doc_comments_parse_and_attach() {
    let src = "/// hello docs\n/// second line\ndef main():\n    /// inner note\n    print(1)\n";
    let tokens = melt::lexer::lex_with_source_id(src, 0)
        .ok()
        .expect("lex failed");
    let prog = melt::parser::parse(tokens).ok().expect("parse failed");
    assert_eq!(
        prog.functions[0].doc.as_deref(),
        Some("hello docs\nsecond line")
    );
}

#[test]
fn split_str_and_join_str() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def main():\n    let parts: [str] = split_str(\"a,b,c\", \",\")\n    print(len(parts))\n    print(parts[1])\n    print(join_str(parts, \"-\"))\n    print(len(split_str(\"a,\", \",\")))\n    print(len(split_str(\"abc\", \"\")))\n    print(join_str(new_str(0), \"-\") == \"\")\n",
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, "3\nb\na-b-c\n2\n3\n1\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn split_join_errors() {
    build_expect_error("def main():\n    print(split_str(\"a\"))\n", "E0227");
    build_expect_error("def main():\n    print(join_str(\"a\", \"-\"))\n", "E0214");
}

#[test]
fn maps_literals_index_and_builtins() {
    let dir = temporary_dir();
    let executable = build_source(
        &dir,
        "def getval(m: {str: i64}, key: str) -> i64:\n    return m[key]\n\ndef main():\n    let ages: {str: i64} = {\"shan\": 30, \"gold\": 2}\n    print(len(ages))\n    print(ages[\"shan\"])\n    print(ages[\"missing\"])\n    print(getval(ages, \"gold\"))\n    print(map_has_i64(ages, \"shan\"))\n    print(map_get_i64(ages, \"nope\", 99))\n    ages[\"melt\"] = 1\n    ages[\"shan\"] = 31\n    print(ages[\"shan\"])\n    print(map_set_i64(ages, \"new\", 5))\n    print(map_set_i64(ages, \"new\", 6))\n    let keys: [str] = map_keys_i64(ages)\n    print(keys[0])\n    for k in ages:\n        print(k)\n    let scores: {str: str} = {\"a\": \"alpha\"}\n    print(scores[\"a\"])\n    print(scores[\"zz\"] == \"\")\n    let empty: {str: i64} = map_new_i64()\n    print(len(empty))\n    let flags: {str: bool} = {\"on\": True}\n    print(flags[\"on\"])\n    print(flags[\"off\"])\n",
    );
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(
        stdout,
        "2\n30\n0\n2\n1\n99\n31\n1\n0\nshan\nshan\ngold\nmelt\nnew\nalpha\n1\n0\n1\n0\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn map_errors() {
    build_expect_error("def main():\n    let m = {}\n", "E0241");
    build_expect_error(
        "def main():\n    let m: {str: i64} = {\"a\": 1}\n    print(map_get_str(m, \"a\", \"x\"))\n",
        "E0244",
    );
    build_expect_error(
        "def main():\n    let m: {str: i64} = {\"a\": 1}\n    print(m[1])\n",
        "E0214",
    );
    build_expect_error("def main():\n    let m: {i64: i64} = {}\n", "E0243");
}

#[test]
fn formatter_canonicalizes_and_is_idempotent() {
    let messy = "def add(a: i64,b: i64)->i64:\n        let t: i64=a+b\n        return t\ndef main():\n    print(add(1,2))\n";
    let formatted = melt::format::format_source(messy)
        .ok()
        .expect("format failed");
    assert_eq!(
        formatted,
        "def add(a: i64, b: i64) -> i64:\n    let t: i64 = a + b\n    return t\n\ndef main() -> unit:\n    print(add(1, 2))\n"
    );
    let twice = melt::format::format_source(&formatted)
        .ok()
        .expect("reformat failed");
    assert_eq!(formatted, twice);
    let commented = melt::format::format_source("def main():\n    # a note\n    print(1)\n");
    assert!(commented.is_err());
}
