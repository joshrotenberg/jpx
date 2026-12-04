//! `jpx --plugin` against fake `claude` and `codex` executables.
//!
//! Each fake host is a shell script that logs its argv and keeps its
//! marketplace and plugin registrations as files, answering the listing
//! commands with the JSON shapes the real CLIs print.
#![cfg(unix)]

use assert_cmd::Command;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const CLAUDE: &str = r#"#!/bin/sh
S="$FAKE_STATE/claude"
echo "$*" >> "$S.log"
case "$*" in
  "plugin marketplace list --json")
    if [ -f "$S.mkt" ]; then
      printf '[{"name":"jpx-local","source":"directory","path":"%s"}]' "$(cat "$S.mkt")"
    else echo '[]'; fi ;;
  "plugin marketplace add "*) printf '%s' "$4" > "$S.mkt" ;;
  "plugin marketplace update jpx-local --json") ;;
  "plugin marketplace remove jpx-local") rm -f "$S.mkt" ;;
  "plugin list --json")
    if [ -f "$S.plugin" ]; then echo '[{"id":"jpx@jpx-local","scope":"user"}]'; else echo '[]'; fi ;;
  "plugin install jpx@jpx-local --scope user --json") touch "$S.plugin" ;;
  "plugin update jpx@jpx-local --scope user --json") ;;
  "plugin uninstall jpx@jpx-local --scope user --json") rm -f "$S.plugin" ;;
  *) echo "unexpected: $*" >&2; exit 2 ;;
esac
"#;

const CODEX: &str = r#"#!/bin/sh
S="$FAKE_STATE/codex"
echo "$*" >> "$S.log"
case "$*" in
  "plugin marketplace list --json")
    if [ -f "$S.mkt" ]; then
      printf '{"marketplaces":[{"name":"jpx-local","root":"%s"}]}' "$(cat "$S.mkt")"
    else echo '{"marketplaces":[]}'; fi ;;
  "plugin marketplace add "*) printf '%s' "$4" > "$S.mkt" ;;
  "plugin marketplace remove jpx-local") rm -f "$S.mkt" ;;
  "plugin list --marketplace jpx-local --json")
    if [ -f "$S.plugin" ]; then echo '{"installed":[{"pluginId":"jpx@jpx-local"}],"available":[]}';
    else echo '{"installed":[],"available":[]}'; fi ;;
  "plugin add jpx@jpx-local --json") touch "$S.plugin" ;;
  "plugin remove jpx@jpx-local") rm -f "$S.plugin" ;;
  *) echo "unexpected: $*" >&2; exit 2 ;;
esac
"#;

struct Fixture {
    tmp: TempDir,
}

impl Fixture {
    /// Fake hosts named in `hosts` are placed in a bin directory used as PATH.
    fn new(hosts: &[&str]) -> Self {
        let tmp = TempDir::new().unwrap();
        for dir in ["bin", "state"] {
            fs::create_dir(tmp.path().join(dir)).unwrap();
        }
        let fixture = Fixture { tmp };
        for host in hosts {
            let script = if *host == "claude" { CLAUDE } else { CODEX };
            let path = fixture.bin().join(host);
            fs::write(&path, script).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fixture
    }

    fn bin(&self) -> PathBuf {
        self.tmp.path().join("bin")
    }

    fn state(&self) -> PathBuf {
        self.tmp.path().join("state")
    }

    fn pkg(&self) -> PathBuf {
        self.tmp.path().join("pkg")
    }

    fn jpx(&self, args: &[&str]) -> Command {
        let mut cmd = Command::cargo_bin("jpx").unwrap();
        // System directories stay on PATH for the scripts' own tools; the
        // real host CLIs are not installed there.
        let path = format!("{}:/usr/bin:/bin", self.bin().display());
        cmd.env("PATH", path)
            .env("FAKE_STATE", self.state())
            .arg("--plugin")
            .args(args)
            .arg("--install-dir")
            .arg(self.pkg());
        cmd
    }

    fn report(&self, args: &[&str]) -> Value {
        let mut full = args.to_vec();
        full.push("--json");
        let out = self.jpx(&full).output().unwrap();
        assert!(
            out.status.success(),
            "jpx --plugin {args:?} failed:\n{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn log(&self, host: &str) -> Vec<String> {
        fs::read_to_string(self.state().join(format!("{host}.log")))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }

    fn clear_logs(&self) {
        for host in ["claude", "codex"] {
            let _ = fs::remove_file(self.state().join(format!("{host}.log")));
        }
    }
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn dry_run_writes_nothing_and_runs_no_host() {
    let f = Fixture::new(&["claude", "codex"]);
    let report = f.report(&["install", "--dry-run"]);
    assert_eq!(report["status"], "planned");
    assert_eq!(report["files"].as_array().unwrap().len(), 8);
    assert!(
        report["steps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["outcome"] == "planned")
    );
    assert!(!f.pkg().exists());
    assert!(f.log("claude").is_empty() && f.log("codex").is_empty());
}

#[test]
fn install_refresh_status_uninstall_round_trip() {
    let f = Fixture::new(&["claude", "codex"]);
    let pkg = f.pkg();
    let dir = pkg.to_str().unwrap();

    let report = f.report(&["install"]);
    assert_eq!(report["status"], "installed");
    assert_eq!(report["installed_version"], VERSION);
    assert_eq!(
        f.log("claude"),
        [
            "plugin marketplace list --json".to_string(),
            format!("plugin marketplace add {dir} --scope user --json"),
            "plugin list --json".into(),
            "plugin install jpx@jpx-local --scope user --json".into(),
        ]
    );
    assert_eq!(
        f.log("codex"),
        [
            "plugin marketplace list --json".to_string(),
            format!("plugin marketplace add {dir} --json"),
            "plugin add jpx@jpx-local --json".into(),
        ]
    );
    let marker = read_json(&pkg.join(".jpx-install.json"));
    assert_eq!(marker["managed_by"], "jpx");
    assert_eq!(marker["cli_version"], VERSION);
    let claude_manifest = read_json(&pkg.join("plugin/jpx/.claude-plugin/plugin.json"));
    assert_eq!(claude_manifest["version"], VERSION);
    let codex_manifest = read_json(&pkg.join("plugin/jpx/.codex-plugin/plugin.json"));
    assert_eq!(codex_manifest["skills"], "./skills/");
    assert!(pkg.join("plugin/jpx/skills/jpx/SKILL.md").is_file());
    assert_eq!(
        read_json(&pkg.join(".claude-plugin/marketplace.json"))["name"],
        "jpx-local"
    );

    // A second install refreshes instead of re-registering.
    f.clear_logs();
    f.report(&["install"]);
    assert_eq!(
        f.log("claude"),
        [
            "plugin marketplace list --json",
            "plugin marketplace update jpx-local --json",
            "plugin list --json",
            "plugin update jpx@jpx-local --scope user --json",
        ]
    );
    assert_eq!(
        f.log("codex"),
        [
            "plugin marketplace list --json",
            "plugin add jpx@jpx-local --json"
        ]
    );

    let status = f.report(&["status"]);
    assert_eq!(status["status"], "checked");
    for host in status["hosts"].as_array().unwrap() {
        assert_eq!(host["marketplace"], true, "{host}");
        assert_eq!(host["plugin"], true, "{host}");
    }

    let report = f.report(&["uninstall"]);
    assert_eq!(report["status"], "uninstalled");
    assert!(!pkg.exists(), "managed directory should be removed");
    let status = f.report(&["status"]);
    for host in status["hosts"].as_array().unwrap() {
        assert_eq!(host["marketplace"], false, "{host}");
        assert_eq!(host["plugin"], false, "{host}");
    }
    assert_eq!(status["installed_version"], Value::Null);
}

#[test]
fn both_skips_a_missing_host_but_an_explicit_host_must_exist() {
    let f = Fixture::new(&["claude"]);
    let report = f.report(&["install"]);
    assert_eq!(report["status"], "installed");
    assert!(
        report["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n.as_str().unwrap().contains("codex CLI not found"))
    );
    assert!(f.log("codex").is_empty());

    let out = f.jpx(&["install", "--host", "codex"]).output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("codex CLI not found"));
}

#[test]
fn refuses_an_unmanaged_directory() {
    let f = Fixture::new(&["claude", "codex"]);
    fs::create_dir(f.pkg()).unwrap();
    fs::write(f.pkg().join("notes.txt"), "mine").unwrap();
    for action in ["install", "uninstall"] {
        let out = f.jpx(&[action]).output().unwrap();
        assert!(!out.status.success(), "{action} should refuse");
        assert!(String::from_utf8_lossy(&out.stderr).contains("refusing to manage"));
    }
    assert_eq!(
        fs::read_to_string(f.pkg().join("notes.txt")).unwrap(),
        "mine"
    );
    assert!(f.log("claude").is_empty() && f.log("codex").is_empty());
}

#[test]
fn refuses_a_marketplace_registered_elsewhere() {
    let f = Fixture::new(&["claude"]);
    fs::write(f.state().join("claude.mkt"), "/somewhere/else").unwrap();
    let out = f.jpx(&["install", "--host", "claude"]).output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("already has a jpx-local marketplace at /somewhere/else"));
    assert_eq!(f.log("claude"), ["plugin marketplace list --json"]);
}

#[test]
fn host_failure_is_reported_with_its_output() {
    let f = Fixture::new(&["claude"]);
    let path = f.bin().join("claude");
    fs::write(
        &path,
        "#!/bin/sh\necho '[]'\n[ \"$3\" = add ] && { echo 'policy denied' >&2; exit 3; }\nexit 0\n",
    )
    .unwrap();
    let out = f
        .jpx(&["install", "--host", "claude", "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["status"], "failed");
    let failed = report["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["outcome"] == "failed")
        .unwrap();
    assert_eq!(failed["exit_code"], 3);
    assert!(failed["stderr"].as_str().unwrap().contains("policy denied"));
}

#[test]
fn a_host_that_hangs_is_stopped_at_the_timeout() {
    let f = Fixture::new(&["codex"]);
    let path = f.bin().join("codex");
    // Listings answer; registering the marketplace hangs.
    fs::write(
        &path,
        "#!/bin/sh\ncase \"$*\" in\n  *list*) echo '{\"marketplaces\":[]}' ;;\n  *) sleep 30 ;;\nesac\n",
    )
    .unwrap();
    let started = std::time::Instant::now();
    let out = f
        .jpx(&["install", "--host", "codex", "--json"])
        .env("JPX_PLUGIN_TIMEOUT", "1")
        .output()
        .unwrap();
    assert!(started.elapsed() < std::time::Duration::from_secs(15));
    assert!(!out.status.success());
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    let failed = report["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["outcome"] == "failed")
        .unwrap();
    assert_eq!(failed["args"][2], "add");
    let note = failed["note"].as_str().unwrap();
    assert!(note.contains("did not finish within 1s"), "{note}");
    assert!(note.contains("JPX_PLUGIN_TIMEOUT=2"), "{note}");
}

#[test]
fn plugin_flags_require_plugin_and_reject_query_flags() {
    Command::cargo_bin("jpx")
        .unwrap()
        .args(["--dry-run", "@"])
        .assert()
        .failure();
    Command::cargo_bin("jpx")
        .unwrap()
        .args(["--plugin", "status", "-f", "x.json"])
        .assert()
        .failure();
}
