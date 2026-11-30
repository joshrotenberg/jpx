//! `--cache`, `--from`, `--cache-list`, and `--cache-clean` against a
//! temporary cache directory.

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tempfile::TempDir;

const DOC: &str = r#"{"items":[{"id":1,"tag":"a"},{"id":2,"tag":null}]}"#;

struct Cache {
    dir: TempDir,
}

impl Cache {
    fn new() -> Self {
        Cache {
            dir: TempDir::new().unwrap(),
        }
    }

    fn root(&self) -> PathBuf {
        self.dir.path().join("cache")
    }

    fn jpx(&self) -> Command {
        let mut cmd = Command::cargo_bin("jpx").unwrap();
        cmd.env("JPX_CACHE_DIR", self.root())
            .env_remove("JPX_COMPACT")
            .env("NO_COLOR", "1");
        cmd
    }

    /// Cache `input` and return the printed handle.
    fn store(&self, input: &str) -> String {
        let out = self
            .jpx()
            .arg("--cache")
            .write_stdin(input)
            .assert()
            .success()
            .stderr("")
            .get_output()
            .stdout
            .clone();
        let handle = String::from_utf8(out).unwrap().trim_end().to_string();
        assert_eq!(handle.len(), 12, "handle: {handle:?}");
        handle
    }

    fn doc(&self, handle: &str) -> PathBuf {
        self.root().join(handle).join("doc.json")
    }
}

fn stdout(cmd: &mut Command) -> String {
    let out = cmd.assert().success().get_output().stdout.clone();
    String::from_utf8(out).unwrap()
}

#[test]
fn cache_prints_a_handle_and_from_queries_it() {
    let cache = Cache::new();
    let handle = cache.store(DOC);

    let entry = cache.root().join(&handle);
    let doc: Value = serde_json::from_slice(&fs::read(entry.join("doc.json")).unwrap()).unwrap();
    assert_eq!(doc, serde_json::from_str::<Value>(DOC).unwrap());
    let schema: Value =
        serde_json::from_slice(&fs::read(entry.join("schema.json")).unwrap()).unwrap();
    assert_eq!(
        schema["properties"]["items"]["items"]["required"],
        json!(["id", "tag"])
    );

    assert_eq!(
        stdout(cache.jpx().args(["--from", &handle, "-c", "items[].id"])),
        "[1,2]\n"
    );
    // A unique prefix of four digits is enough, and --schema works on it.
    let schema: Value = serde_json::from_str(&stdout(cache.jpx().args([
        "--from",
        &handle[..4],
        "--schema",
        "items[0].tag",
    ])))
    .unwrap();
    assert_eq!(schema, json!({"type": "string"}));
    assert!(stdout(cache.jpx().args(["--from", &handle, "--stats"])).contains("DATA STATISTICS"));
    assert!(stdout(cache.jpx().args(["--from", &handle, "--paths"])).contains("items[0].tag"));
    // Like --schema, --paths describes the result of an expression.
    assert_eq!(
        stdout(
            cache
                .jpx()
                .args(["--from", &handle, "--paths", "items[0].tag"])
        ),
        ".\n"
    );
}

#[test]
fn cache_with_output_reports_the_handle_on_stderr() {
    let cache = Cache::new();
    let handle = cache.store(DOC);
    cache
        .jpx()
        .args(["--cache", "-c", "length(items)"])
        .write_stdin(DOC)
        .assert()
        .success()
        .stdout("2\n")
        .stderr(format!(
            "jpx: cached {} bytes as {handle}; query it with --from {handle}\n",
            fs::metadata(cache.doc(&handle)).unwrap().len()
        ));
    cache
        .jpx()
        .args(["--cache", "-q", "--schema", "-c", "items[0].id"])
        .write_stdin(DOC)
        .assert()
        .success()
        .stdout("{\"type\":\"integer\"}\n")
        .stderr("");
}

#[test]
fn handle_depends_on_data_not_key_order_or_formatting() {
    let cache = Cache::new();
    let handle = cache.store(r#"{"b": [true, null], "a": 1}"#);
    // SHA-256 of the key-sorted compact document {"a":1,"b":[true,null]}.
    assert_eq!(handle, "1cc69c7fa236");
    assert_eq!(
        cache.store("{\n  \"a\": 1,\n  \"b\": [true, null]\n}\n"),
        handle
    );
    let entries = fs::read_dir(cache.root()).unwrap().count();
    assert_eq!(entries, 1, "the same data is stored once");
    assert_ne!(cache.store(r#"{"a":2}"#), handle);
}

#[test]
fn slurp_caches_lines_as_one_array_and_line_by_line_input_is_refused() {
    let cache = Cache::new();
    let lines = "{\"a\":1}\n{\"a\":2}\n";
    let out = cache
        .jpx()
        .args(["--cache", "-s"])
        .write_stdin(lines)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let handle = String::from_utf8(out).unwrap().trim_end().to_string();
    assert_eq!(
        stdout(cache.jpx().args(["--from", &handle, "-c", "[].a"])),
        "[1,2]\n"
    );

    cache
        .jpx()
        .args(["--cache", "-R"])
        .write_stdin("x\ny\n")
        .assert()
        .failure()
        .stderr(predicate::str::contains("Add -s"));
    for conflict in [&["--stream"][..], &["--per-file", "-f", "a.json"], &["-n"]] {
        cache
            .jpx()
            .arg("--cache")
            .args(conflict)
            .write_stdin(lines)
            .assert()
            .failure()
            .code(2);
    }
}

#[test]
fn from_reports_bad_unknown_and_ambiguous_handles() {
    let cache = Cache::new();
    cache
        .jpx()
        .args(["--from", "XYZ", "@"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("is not a cache handle"));
    cache
        .jpx()
        .args(["--from", "abcd", "@"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "No cached document matches 'abcd'",
        ));

    // Two entries sharing a prefix.
    for handle in ["abcdef000001", "abcdef000002"] {
        let dir = cache.root().join(handle);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("doc.json"), "{}").unwrap();
    }
    cache
        .jpx()
        .args(["--from", "abcdef", "@"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("matches 2 cached documents"));
    assert_eq!(
        stdout(cache.jpx().args(["--from", "abcdef000002", "-c", "@"])),
        "{}\n"
    );

    for conflict in [&["-f", "x.json"][..], &["-n"], &["-s"], &["--stream"]] {
        cache
            .jpx()
            .args(["--from", "abcdef000002"])
            .args(conflict)
            .assert()
            .failure()
            .code(2);
    }
}

fn set_last_used(doc: &Path, age: Duration) {
    let file = fs::OpenOptions::new().write(true).open(doc).unwrap();
    file.set_modified(SystemTime::now() - age).unwrap();
}

#[test]
fn list_clean_and_age_pruning() {
    let cache = Cache::new();
    assert_eq!(stdout(cache.jpx().arg("--cache-list")), "");

    let old = cache.store(r#"{"old":true}"#);
    let recent = cache.store(r#"{"recent":true}"#);
    set_last_used(&cache.doc(&old), Duration::from_secs(3600));
    let listing = stdout(cache.jpx().arg("--cache-list"));
    let lines: Vec<&str> = listing.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines[0].starts_with(&recent),
        "most recent first: {listing}"
    );
    assert!(lines[1].starts_with(&old) && lines[1].contains("used 1h ago"));

    // Reading an entry marks it used.
    stdout(cache.jpx().args(["--from", &old, "@"]));
    assert!(stdout(cache.jpx().arg("--cache-list")).starts_with(&old));

    // Writing a new entry removes entries unused for more than 7 days.
    set_last_used(&cache.doc(&old), Duration::from_secs(8 * 24 * 3600));
    let newest = cache.store(r#"{"newest":true}"#);
    assert!(!cache.root().join(&old).exists());
    assert!(cache.root().join(&recent).exists());

    // Clean removes only cache entries.
    fs::write(cache.root().join("notes.txt"), "keep").unwrap();
    cache
        .jpx()
        .arg("--cache-clean")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("Removed 2 cached documents"));
    assert!(!cache.root().join(&newest).exists());
    assert!(cache.root().join("notes.txt").exists());
}

#[test]
fn cache_flags_reject_agent_modes() {
    let cache = Cache::new();
    for args in [
        &["--cache", "--skills"][..],
        &["--from", "abcd", "--plugin", "status"],
        &["--cache-list", "--skills"],
        &["--cache-clean", "-f", "x.json"],
        &["--cache-list", "--cache-clean"],
    ] {
        cache.jpx().args(args).assert().failure().code(2);
    }
}
