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
    let dir = std::env::temp_dir().join(format!("melt-pkg-test-{}-{nonce}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn exe_name() -> &'static str {
    if cfg!(windows) {
        "gold-program.exe"
    } else {
        "gold-program"
    }
}

/// Build a standalone Gold source (builtin/native packages only) and run it.
fn run_native(source: &str, expected: &str) {
    run_native_in(&temporary_dir(), source, expected);
}

fn run_native_in(dir: &std::path::Path, source: &str, expected: &str) {
    let src = dir.join("main.gold");
    fs::write(&src, source).unwrap();
    let executable = dir.join(exe_name());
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
    let run = Command::new(&executable).output().unwrap();
    assert!(
        run.status.success(),
        "program failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, expected);
    fs::remove_dir_all(dir).unwrap();
}

/// Build a small project depending on a pure-Gold package by path and run it.
fn run_project(package: &str, source: &str, expected: &str) {
    let dir = temporary_dir();
    fs::create_dir_all(dir.join("src")).unwrap();
    let pkg_path = workspace().join("packages").join(package);
    let pkg_str = pkg_path.to_string_lossy().replace('\\', "/");
    let manifest = format!(
        "[package]\nname = \"probe\"\nversion = \"0.1.0\"\nentry = \"src/main.gold\"\n\n[dependencies]\n{package} = {{ path = \"{pkg_str}\" }}\n"
    );
    fs::write(dir.join("melt.toml"), manifest).unwrap();
    fs::write(dir.join("src/main.gold"), source).unwrap();
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&dir)
        .arg("build")
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "project build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let executable =
        dir.join(".melt/build/probe-0.1.0")
            .join(if cfg!(windows) { "main.exe" } else { "main" });
    assert!(executable.is_file(), "missing {}", executable.display());
    let run = Command::new(&executable).output().unwrap();
    assert!(
        run.status.success(),
        "program failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let stdout = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(stdout, expected);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn math_new_functions() {
    run_native(
        r#"import math
def main():
    print(math.lerp_i64(0, 10, 0.25))
    print(math.median_i64(9, 1, 5))
    print(math.product_i64([2, 3, 4]))
    print(math.product_f64([1.5, 2.0]))
    print(math.dot3(1.0, 2.0, 3.0, 4.0, 5.0, 6.0))
    print(math.length3(3.0, 4.0, 12.0))
"#,
        "3\n5\n24\n3\n32\n13\n",
    );
}

#[test]
fn text_new_functions() {
    run_native(
        r#"import text
def main():
    print(text.reversed("abc"))
    print(text.title_case("hELLO  wORLD"))
    print(text.word_count("  one two  three "))
    print(text.word_count(""))
    print(text.reversed("Gold") == "dloG")
"#,
        "cba\nHello  World\n3\n0\n1\n",
    );
}

#[test]
fn file_new_functions() {
    let dir = temporary_dir();
    let base = dir.to_string_lossy().replace('\\', "/");
    let sub = format!("{base}/sub");
    let src = format!("{sub}/a.txt");
    let dst = format!("{sub}/b.txt");
    let source = format!(
        r#"import file
def main():
    print(file.make_dirs("{sub}"))
    print(write_file("{src}", "hello"))
    print(file.file_size("{src}"))
    print(file.copy_file("{src}", "{dst}"))
    print(file.list_names("{sub}"))
    print(file.delete_file("{dst}"))
    print(file.exists("{dst}"))
    print(file.file_size("{dst}"))
"#
    );
    run_native_in(&dir, &source, "1\n1\n5\n1\na.txt\nb.txt\n1\n0\n-1\n");
}

#[test]
fn time_new_functions() {
    run_native(
        r#"import time
def main():
    print(time.iso_date_from_unix(0))
    print(time.iso_time_from_unix(0))
    print(time.iso_date_from_unix(1700000000))
    print(time.iso_time_from_unix(1700000000))
    print(time.iso_date_from_unix(-1))
    print(time.iso_time_from_unix(-1))
    print(time.iso_date_from_unix(951782400))
    time.sleep_ms(1)
    print(time.wall_seconds() > 1700000000.0)
"#,
        "1970-01-01\n00:00:00\n2023-11-14\n22:13:20\n1969-12-31\n23:59:59\n2000-02-29\n1\n",
    );
}

#[test]
fn term_color_helpers() {
    let dir = temporary_dir();
    let src = dir.join("main.gold");
    fs::write(
        &src,
        "import term\ndef main():\n    print(term.red_text(\"hot\"))\n    print(term.bold_text(\"loud\"))\n    print(term.color_text(\"sky\", 34))\n",
    )
    .unwrap();
    let executable = dir.join(exe_name());
    let build = Command::new(env!("CARGO_BIN_EXE_melt"))
        .current_dir(&dir)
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
    let run = Command::new(&executable).output().unwrap();
    assert!(run.status.success());
    assert!(run.stdout.windows(12).any(|w| w == b"\x1b[31mhot\x1b[0m"));
    assert!(run.stdout.windows(12).any(|w| w == b"\x1b[1mloud\x1b[0m"));
    assert!(run.stdout.windows(12).any(|w| w == b"\x1b[34msky\x1b[0m"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nn_derivative_helpers() {
    run_native(
        r#"import nn
def main():
    print(nn.sigmoid_deriv(0.0))
    print(nn.tanh_deriv(0.0))
    print(nn.relu_deriv(2.0))
    print(nn.relu_deriv(-1.0))
    print(nn.relu_deriv(0.0))
"#,
        "0.25\n1\n1\n0\n0\n",
    );
}

#[test]
fn json_new_functions() {
    run_native(
        r#"import json
def main():
    print(json.count_keys("{\"a\":1,\"b\":2}", "$"))
    print(json.count_keys("{\"a\":1}", "$.a"))
    print(json.count_keys("not json", "$"))
    print(json.merge_objects("{\"a\":1,\"b\":2}", "{\"b\":3,\"c\":4}"))
    print(json.merge_objects("{\"a\":1}", "[1,2]") == "")
    print(json.merge_objects("{\"a\":{\"x\":1}}", "{\"a\":{\"y\":2}}"))
"#,
        "2\n-1\n-1\n{\"a\":1,\"b\":3,\"c\":4}\n1\n{\"a\":{\"y\":2}}\n",
    );
}

#[test]
fn window_title_and_clipboard_link() {
    // Compile + link check for the new gui.c symbols, plus a safe runtime
    // call: title on handle 0 fails cleanly, clipboard reads as a string.
    // (set_clipboard_text is deliberately not called: it would clobber the
    // user's clipboard.)
    run_native(
        r#"import window
def main():
    print(window.set_window_title(0, "nope"))
    print(len(window.get_clipboard_text()) >= 0)
"#,
        "0\n1\n",
    );
}

#[test]
fn csv_package() {
    run_project(
        "csv",
        r#"import csv
def main():
    let line: str = "a,\"b,c\",\"d\"\"e\",,f"
    let fields: [str] = csv.parse_csv_line(line)
    print(len(fields))
    print(fields[1])
    print(fields[2])
    print(fields[3])
    print(fields[3] == "")
    print(csv.csv_column(line, 4))
    print(csv.csv_column(line, 99) == "")
    print(csv.join_csv_line(fields) == line)
    print(csv.csv_col_count("x,y,z"))
"#,
        "5\nb,c\nd\"e\n\n1\nf\n1\n1\n3\n",
    );
}

#[test]
fn calendar_package() {
    run_project(
        "calendar",
        r#"import calendar
def main():
    print(calendar.is_leap_year(2000))
    print(calendar.is_leap_year(1900))
    print(calendar.is_leap_year(2024))
    print(calendar.days_in_month(2024, 2))
    print(calendar.days_in_month(2023, 2))
    print(calendar.days_in_month(2024, 13))
    print(calendar.day_of_week(1970, 1, 1))
    print(calendar.day_of_week(2024, 1, 1))
    print(calendar.days_from_civil(1970, 1, 1))
    print(calendar.days_from_civil(2000, 2, 29))
    let epoch: [i64] = calendar.civil_from_days(0)
    print(epoch[0])
    print(epoch[1])
    print(epoch[2])
    let before: [i64] = calendar.civil_from_days(calendar.days_from_civil(1969, 12, 31))
    print(before[0])
    print(before[1])
    print(before[2])
"#,
        "1\n0\n1\n29\n28\n0\n4\n1\n0\n11016\n1970\n1\n1\n1969\n12\n31\n",
    );
}

#[test]
fn hash_package() {
    run_project(
        "hash",
        r#"import hash
def main():
    print(hash.fnv1a(""))
    print(hash.fnv1a("a"))
    print(hash.fnv1a("abc"))
    print(hash.djb2(""))
    print(hash.djb2("abc"))
    print(hash.crc32(""))
    print(hash.crc32("123456789"))
    print(hash.crc32("abc"))
"#,
        "18652613\n1678518572\n440920331\n5381\n193485963\n0\n3421780262\n891568578\n",
    );
}

#[test]
fn fmt_package() {
    run_project(
        "fmt",
        r#"import fmt
def main():
    print("[" + fmt.fmt_pad_left("hi", 5) + "]")
    print("[" + fmt.fmt_pad_right("hi", 5) + "]")
    print("[" + fmt.fmt_center("hi", 6) + "]")
    print("[" + fmt.fmt_center("hi", 5) + "]")
    print(fmt.fmt_pad_left_fill("hi", 5, "*"))
    print(fmt.fmt_int_commas(1234567))
    print(fmt.fmt_int_commas(-1234))
    print(fmt.fmt_int_commas(0))
    print(fmt.fmt_bytes(512))
    print(fmt.fmt_bytes(1536))
    print(fmt.fmt_bytes(1048576))
    print(fmt.fmt_bytes(1073741824))
"#,
        "[   hi]\n[hi   ]\n[  hi  ]\n[ hi  ]\n***hi\n1,234,567\n-1,234\n0\n512 B\n1.5 KB\n1.0 MB\n1.0 GB\n",
    );
}

#[test]
fn env_new_functions() {
    run_native(
        r#"import env
def main():
    print(env.set_env("GOLDMELT_TEST_VAR", "42"))
    print(env.get_env("GOLDMELT_TEST_VAR"))
    print(env.has_env("GOLDMELT_TEST_VAR"))
    print(env.remove_env("GOLDMELT_TEST_VAR"))
    print(env.has_env("GOLDMELT_TEST_VAR"))
    print(env.get_env("GOLDMELT_TEST_VAR") == "")
    print(len(env.current_dir()) > 0)
    print(len(env.home_dir()) > 0)
    print(len(env.platform()) > 0)
    print(env.set_env("BAD=NAME", "x"))
"#,
        "1\n42\n1\n1\n0\n1\n1\n1\n1\n0\n",
    );
}

#[test]
fn url_package() {
    run_project(
        "url",
        r#"import url
def main():
    let u: str = "https://user@example.com:8080/a/b?x=1#frag"
    print(url.url_scheme(u))
    print(url.url_host(u))
    print(url.url_port(u))
    print(url.url_path(u))
    print(url.url_query(u))
    print(url.url_fragment(u))
    print(url.url_port("https://example.com/"))
    print(url.url_path("https://example.com") == "")
    print(url.url_encode("a b&c/d"))
    print(url.url_decode("a%20b+c%26d"))
    print(url.url_is_absolute(u))
    print(url.url_is_absolute("/just/a/path"))
"#,
        "https\nexample.com\n8080\n/a/b\nx=1\nfrag\n-1\n1\na%20b%26c%2Fd\na b c&d\n1\n0\n",
    );
}

#[test]
fn base64_package() {
    run_project(
        "base64",
        r#"import base64
def main():
    print(base64.b64_encode("hello"))
    print(base64.b64_decode("aGVsbG8="))
    print(base64.b64_encode(""))
    print(base64.b64_decode("aGVsbG8"))
    print(base64.b64_decode("!!!"))
    print(base64.b64url_encode("hello?"))
    print(base64.b64_decode(base64.b64_encode("round trip!")))
"#,
        "aGVsbG8=\nhello\n\n\n\naGVsbG8_\nround trip!\n",
    );
}

#[test]
fn https_validity_and_offline_failures() {
    // No network is touched: invalid URLs fail before any socket opens.
    run_native(
        r#"import https
def main():
    print(https.valid_url("https://example.com/x?y=1"))
    print(https.valid_url("http://example.com"))
    print(https.valid_url("ftp://example.com"))
    print(https.valid_url("example.com"))
    print(https.valid_url("https://"))
    print(https.get_status("not a url"))
    print(https.get_text("not a url") == "")
    print(https.post_status("not a url", "x", "text/plain"))
"#,
        "1\n1\n0\n0\n0\n-1\n1\n-1\n",
    );
}

#[test]
fn path_package() {
    run_project(
        "path",
        r#"import path
def main():
    print(path.path_join("a/b", "c.txt"))
    print(path.path_join("a/b/", "/root"))
    print(path.path_dirname("a/b/c.txt"))
    print(path.path_dirname("file.txt"))
    print(path.path_basename("a/b/c.txt"))
    print(path.path_ext("a.tar.gz"))
    print(path.path_stem("a.tar.gz"))
    print(path.path_ext(".gitignore") == "")
    print(path.path_is_absolute("C:\\x"))
    print(path.path_is_absolute("a/b"))
    print(path.path_with_ext("a/b.txt", "log"))
    print(path.path_with_ext("file", "md"))
"#,
        "a/b/c.txt\n/root\na/b\n.\nc.txt\ngz\na.tar\n1\n1\n0\na/b.log\nfile.md\n",
    );
}

#[test]
fn args_package() {
    run_project(
        "args",
        r#"import args
def main():
    let argv: [str] = ["prog", "--name", "shan", "--count=3", "--verbose", "file1", "--", "--notflag"]
    print(args.args_has_flag(argv, "--verbose"))
    print(args.args_has_flag(argv, "--missing"))
    print(args.args_flag_value(argv, "--name", "FB"))
    print(args.args_flag_value(argv, "--count", "FB"))
    print(args.args_flag_value(argv, "--missing", "FB"))
    print(args.args_count_flag(argv, "--name"))
    let pos: [str] = args.args_positional(argv)
    print(len(pos))
    print(pos[0])
    print(pos[1])
    print(pos[2])
    print(pos[3])
"#,
        "1\n0\nshan\n3\nFB\n1\n4\nprog\nshan\nfile1\n--notflag\n",
    );
}

#[test]
fn crypto_package() {
    run_project(
        "crypto",
        r#"import crypto
def main():
    print(crypto.sha256_hex(""))
    print(crypto.sha256_hex("abc"))
    print(crypto.sha256_hex("The quick brown fox jumps over the lazy dog"))
"#,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\nba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\nd7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592\n",
    );
}

#[test]
fn toml_package() {
    run_project(
        "toml",
        r#"import toml
def main():
    let doc: str = "title = \"Shan App\"\nversion = 3\ndebug = true\n\n[server]\nhost = \"localhost\"\nport = 8080 # dev port\n\n[owner]\nname = 'shan'\n"
    print(toml.toml_get(doc, "", "title"))
    print(toml.toml_get_i64(doc, "", "version", 0))
    print(toml.toml_get_bool(doc, "", "debug", False))
    print(toml.toml_get(doc, "server", "host"))
    print(toml.toml_get_i64(doc, "server", "port", 0))
    print(toml.toml_get(doc, "owner", "name"))
    print(toml.toml_get(doc, "", "missing") == "")
    print(toml.toml_get_i64(doc, "", "missing", 9))
    let secs: [str] = toml.toml_sections(doc)
    print(len(secs))
    print(secs[0])
    print(secs[1])
    let keys: [str] = toml.toml_keys(doc, "server")
    print(len(keys))
    print(keys[0])
    print(keys[1])
"#,
        "Shan App\n3\n1\nlocalhost\n8080\nshan\n1\n9\n2\nserver\nowner\n2\nhost\nport\n",
    );
}

#[test]
fn httpserver_offline_cases() {
    // No client connects: invalid ports and empty-state calls only.
    run_native(
        r#"import httpserver
def main():
    print(httpserver.listen(0))
    print(httpserver.listen(99999))
    print(httpserver.close())
    print(httpserver.accept() == "")
    print(httpserver.listen(49831))
    print(httpserver.close())
    print(httpserver.close())
"#,
        "0\n0\n0\n1\n1\n1\n0\n",
    );
}

#[test]
fn regex_package() {
    run_project(
        "regex",
        r#"import regex
def main():
    print(regex.regex_test("[0-9]+", "abc123"))
    print(regex.regex_test("^abc$", "abc"))
    print(regex.regex_test("^abc$", "abcd"))
    print(regex.regex_find("[aeiou]+", "queueing"))
    print(regex.regex_full_match("\\d\\d\\d", "042"))
    print(regex.regex_full_match("\\d\\d\\d", "42"))
    print(regex.regex_replace("[0-9]", "a1b2c3", "*"))
    print(regex.regex_count("a.c", "abc axc aac"))
    print(regex.regex_test("colou?r", "color"))
    print(regex.regex_find("\\s+", "a  b"))
"#,
        "1\n1\n0\nueuei\n1\n0\na*b*c*\n3\n1\n  \n",
    );
}

#[test]
fn crypto_uuid_shape() {
    run_project(
        "crypto",
        r#"import crypto
def main():
    let u: str = crypto.uuid_new()
    print(len(u))
    print(substr(u, 8, 1) == "-")
    print(substr(u, 13, 1) == "-")
    print(substr(u, 14, 1) == "4")
"#,
        "36\n1\n1\n1\n",
    );
}

#[cfg(windows)]
#[test]
fn process_new_functions() {
    run_native(
        r#"import process
def main():
    print(process.status("cmd /C exit 7"))
    print(process.status("no-such-program-xyz-123"))
    print(len(process.capture("cmd /C echo hello")))
    print(len(process.which("cmd")) > 0)
    print(process.which("no-such-program-xyz-123") == "")
"#,
        "7\n-1\n7\n1\n1\n",
    );
}

#[test]
fn net_offline_cases() {
    run_native(
        r#"import net
def main():
    print(net.connect("127.0.0.1", 1))
    print(net.close())
    print(net.write("x"))
    print(net.close())
"#,
        "0\n0\n0\n0\n",
    );
}
