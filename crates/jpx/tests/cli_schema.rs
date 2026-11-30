//! `--schema`: print the merged JSON Schema of the input or the result.

use assert_cmd::Command;
use serde_json::{Value, json};
use std::fs;

fn jpx() -> Command {
    let mut cmd = Command::cargo_bin("jpx").unwrap();
    cmd.env_remove("JPX_COMPACT").env("NO_COLOR", "1");
    cmd
}

fn schema_of(cmd: &mut Command) -> Value {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "jpx failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

const RECORDS: &str = r#"{"items":[{"id":1,"tag":"a"},{"id":2,"tag":null,"extra":[1,"x"]}]}"#;

fn records_item_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": {"type": "integer"},
            "tag": {"type": ["null", "string"]},
            "extra": {"type": "array", "items": {"type": ["integer", "string"]}}
        },
        "required": ["id", "tag"]
    })
}

#[test]
fn schema_of_stdin_merges_every_element() {
    let schema = schema_of(jpx().arg("--schema").write_stdin(RECORDS));
    assert_eq!(
        schema,
        json!({
            "type": "object",
            "properties": {"items": {"type": "array", "items": records_item_schema()}},
            "required": ["items"]
        })
    );
}

#[test]
fn schema_of_an_expression_result_and_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("records.json");
    fs::write(&path, RECORDS).unwrap();
    let schema = schema_of(jpx().args(["--schema", "items[0]", "-f"]).arg(&path));
    assert_eq!(
        schema,
        json!({
            "type": "object",
            "properties": {"id": {"type": "integer"}, "tag": {"type": "string"}},
            "required": ["id", "tag"]
        })
    );
}

#[test]
fn schema_respects_output_flags() {
    let out = jpx()
        .args(["--schema", "-c", "-S", "items[0].id"])
        .write_stdin(RECORDS)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(out, b"{\"type\":\"integer\"}\n");

    let out = jpx()
        .args(["--schema", "-y", "items[0].id"])
        .write_stdin(RECORDS)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    assert_eq!(String::from_utf8(out).unwrap(), "type: integer\n");
}

#[test]
fn stream_merges_lines_and_skips_null_results() {
    let ndjson = "{\"a\":1}\n{\"a\":null,\"b\":\"x\"}\n\n{\"a\":2.5}\n";
    assert_eq!(
        schema_of(jpx().args(["--schema", "--stream"]).write_stdin(ndjson)),
        json!({
            "type": "object",
            "properties": {"a": {"type": ["null", "number"]}, "b": {"type": "string"}},
            "required": ["a"]
        })
    );
    // `b` is null on two of three lines; those results are skipped.
    assert_eq!(
        schema_of(
            jpx()
                .args(["--schema", "--stream", "b"])
                .write_stdin(ndjson)
        ),
        json!({"type": "string"})
    );
    // Slurp yields one array of lines instead.
    assert_eq!(
        schema_of(jpx().args(["--schema", "-s"]).write_stdin(ndjson))["type"],
        "array"
    );
}

#[test]
fn per_file_merges_across_files() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.json");
    let second = dir.path().join("second.json");
    fs::write(&first, r#"{"x":1}"#).unwrap();
    fs::write(&second, r#"{"x":"s","y":true}"#).unwrap();
    assert_eq!(
        schema_of(
            jpx()
                .args(["--schema", "--per-file", "-f"])
                .arg(&first)
                .arg("-f")
                .arg(&second),
        ),
        json!({
            "type": "object",
            "properties": {"x": {"type": ["integer", "string"]}, "y": {"type": "boolean"}},
            "required": ["x"]
        })
    );
}

#[test]
fn schema_conflicts_with_non_query_modes_and_row_formats() {
    for other in [
        &["--stats"][..],
        &["--paths"],
        &["--explain"],
        &["--csv"],
        &["--tsv"],
        &["-t"],
        &["-l"],
        &["--columns", "a"],
        &["--skills"],
        &["--plugin", "status"],
    ] {
        jpx()
            .arg("--schema")
            .args(other)
            .write_stdin("{}")
            .assert()
            .failure()
            .code(2);
    }
}

#[test]
fn schema_describes_objects_keyed_by_data_as_maps() {
    // NDJSON packages, each naming its own features.
    let lines: String = (0..30)
        .map(|p| format!("{{\"name\":\"pkg{p}\",\"features\":{{\"f{p}\":[\"dep\"]}}}}\n"))
        .collect();
    let schema = schema_of(jpx().args(["--stream", "--schema"]).write_stdin(lines));
    let features = &schema["properties"]["features"];
    assert_eq!(
        features["additionalProperties"],
        json!({"type": "array", "items": {"type": "string"}})
    );
    assert_eq!(features["description"], json!("30 distinct keys"));
    assert!(features.get("properties").is_none());
}
