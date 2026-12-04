//! Install, remove, and inspect the jpx agent plugin for Claude Code and Codex.
//!
//! The package is embedded in the binary. Installation writes it, plus a local
//! marketplace, to a managed directory and registers that marketplace with each
//! host through the host's own CLI, run as argv without a shell.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::args::{PluginAction, PluginHost};

const PLUGIN: &str = "jpx";
const MARKETPLACE: &str = "jpx-local";
const PLUGIN_ID: &str = "jpx@jpx-local";
const MARKER: &str = ".jpx-install.json";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How long one host command may run before it is stopped.
const DEFAULT_HOST_TIMEOUT: Duration = Duration::from_secs(180);
/// Overrides [`DEFAULT_HOST_TIMEOUT`], in whole seconds.
const TIMEOUT_ENV: &str = "JPX_PLUGIN_TIMEOUT";
const MAX_OUTPUT: u64 = 64 * 1024;

const MANIFEST: &str = include_str!("../plugin/jpx/plugin.json");
const README: &str = include_str!("../plugin/jpx/README.md");
const SKILL: &str = include_str!("../plugin/jpx/skills/jpx/SKILL.md");

pub(crate) struct Options {
    pub action: PluginAction,
    pub host: PluginHost,
    pub dry_run: bool,
    pub install_dir: Option<PathBuf>,
    pub claude_bin: Option<PathBuf>,
    pub codex_bin: Option<PathBuf>,
    pub json: bool,
    pub compact: bool,
}

#[derive(Deserialize, Serialize)]
struct Marker {
    format_version: u32,
    managed_by: String,
    cli_version: String,
}

#[derive(Serialize)]
struct Step {
    host: &'static str,
    executable: PathBuf,
    args: Vec<String>,
    /// `planned`, `ok`, `failed`, or `skipped`.
    outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    exit_code: Option<i32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    stdout: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    stderr: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
}

#[derive(Serialize)]
struct HostStatus {
    host: &'static str,
    executable: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    marketplace: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plugin: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct Report {
    schema_version: u32,
    action: &'static str,
    cli_version: &'static str,
    /// `planned`, `installed`, `uninstalled`, `checked`, or `failed`.
    status: &'static str,
    install_dir: PathBuf,
    /// Version recorded by the managed package, if one is present.
    installed_version: Option<String>,
    files: Vec<PathBuf>,
    hosts: Vec<HostStatus>,
    steps: Vec<Step>,
    notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

/// One host whose CLI was found.
struct Host {
    name: &'static str,
    bin: PathBuf,
}

pub(crate) fn run(options: Options) -> Result<i32> {
    let dir = install_dir(options.install_dir.as_deref())?;
    let mut report = Report {
        schema_version: 1,
        action: match options.action {
            PluginAction::Install => "install",
            PluginAction::Uninstall => "uninstall",
            PluginAction::Status => "status",
        },
        cli_version: VERSION,
        status: "failed",
        install_dir: dir.clone(),
        installed_version: None,
        files: Vec::new(),
        hosts: Vec::new(),
        steps: Vec::new(),
        notes: Vec::new(),
        error: None,
    };

    let result = execute(&options, &dir, &mut report);
    if let Err(error) = &result {
        report.status = "failed";
        report.error = Some(format!("{error:#}"));
    }
    print_report(&report, options.json, options.compact)?;
    Ok(if report.status == "failed" { 1 } else { 0 })
}

fn execute(options: &Options, dir: &Path, report: &mut Report) -> Result<()> {
    let state = inspect_dir(dir)?;
    report.installed_version = state.clone().flatten();
    host_timeout()?;
    let hosts = resolve_hosts(options, report)?;

    match options.action {
        PluginAction::Status => {
            for host in &hosts {
                report.hosts.push(host_status(host, dir));
            }
            if state.is_none() {
                report.notes.push("package is not installed".into());
            } else if report.installed_version.as_deref() != Some(VERSION) {
                report.notes.push(format!(
                    "package is from jpx {}; run `jpx --plugin install` to refresh it to {VERSION}",
                    report.installed_version.as_deref().unwrap_or("unknown")
                ));
            }
            report.status = "checked";
        }
        PluginAction::Install => {
            if hosts.is_empty() {
                bail!(
                    "no host CLI found; install Claude Code or Codex, or pass --claude-bin/--codex-bin"
                );
            }
            report.files = package()
                .iter()
                .map(|(name, _)| dir.join(name))
                .chain([dir.join(MARKER)])
                .collect();
            if options.dry_run {
                for host in &hosts {
                    for (args, when) in install_commands(host, dir)
                        .into_iter()
                        .zip(install_conditions(host))
                    {
                        let mut step = planned(host, args);
                        step.note = when.map(str::to_owned);
                        report.steps.push(step);
                    }
                }
                report.status = "planned";
                return Ok(());
            }
            write_package(dir)?;
            for host in &hosts {
                install_host(host, dir, report)?;
            }
            report.installed_version = Some(VERSION.into());
            report
                .notes
                .push("reload plugins or start a new host session to load the skill".into());
            report.status = "installed";
        }
        PluginAction::Uninstall => {
            if state.is_some() {
                report.files = managed_files(dir);
            }
            if options.dry_run {
                for host in &hosts {
                    for args in uninstall_commands(host) {
                        let mut step = planned(host, args);
                        step.note = Some("if registered".into());
                        report.steps.push(step);
                    }
                }
                report.status = "planned";
                return Ok(());
            }
            for host in &hosts {
                uninstall_host(host, dir, report)?;
            }
            if state.is_some() {
                remove_package(dir)?;
            } else {
                report.notes.push("no managed package to remove".into());
            }
            report.installed_version = None;
            report.status = "uninstalled";
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Package
// ---------------------------------------------------------------------------

fn pretty(value: &Value) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value).expect("static JSON");
    bytes.push(b'\n');
    bytes
}

/// Every file in the managed directory except the marker, relative to it.
fn package() -> Vec<(&'static str, Vec<u8>)> {
    let portable: Value = serde_json::from_str(MANIFEST).expect("bundled plugin.json");
    let native = json!({
        "name": PLUGIN,
        "version": VERSION,
        "description": portable["description"],
        "author": portable["author"],
        "license": "MIT OR Apache-2.0",
    });
    let mut codex = native.clone();
    codex["skills"] = json!("./skills/");
    codex["interface"] = portable["extensions"]["com.openai"]["interface"].clone();
    vec![
        ("plugin/jpx/plugin.json", MANIFEST.as_bytes().to_vec()),
        ("plugin/jpx/README.md", README.as_bytes().to_vec()),
        ("plugin/jpx/skills/jpx/SKILL.md", SKILL.as_bytes().to_vec()),
        ("plugin/jpx/.claude-plugin/plugin.json", pretty(&native)),
        ("plugin/jpx/.codex-plugin/plugin.json", pretty(&codex)),
        (
            ".claude-plugin/marketplace.json",
            pretty(&json!({
                "name": MARKETPLACE,
                "owner": portable["author"],
                "description": "The jpx plugin embedded in the local jpx executable",
                "plugins": [{
                    "name": PLUGIN,
                    "source": "./plugin/jpx",
                    "version": VERSION,
                    "description": portable["description"],
                }],
            })),
        ),
        (
            ".agents/plugins/marketplace.json",
            pretty(&json!({
                "name": MARKETPLACE,
                "interface": {"displayName": "jpx local"},
                "plugins": [{
                    "name": PLUGIN,
                    "source": {"source": "local", "path": "./plugin/jpx"},
                    "policy": {"installation": "AVAILABLE", "authentication": "ON_INSTALL"},
                    "category": "Developer Tools",
                }],
            })),
        ),
    ]
}

fn normalize(path: &Path) -> Result<PathBuf> {
    let joined = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut out = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    bail!("install directory escapes the filesystem root");
                }
            }
            _ => out.push(part.as_os_str()),
        }
    }
    if out.parent().is_none() || out.to_str().is_none() {
        bail!("install directory must be a non-root UTF-8 path");
    }
    Ok(out)
}

fn install_dir(explicit: Option<&Path>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return normalize(path);
    }
    if let Some(path) = std::env::var_os("XDG_DATA_HOME").filter(|p| !p.is_empty()) {
        let path = PathBuf::from(path);
        if !path.is_absolute() {
            bail!("XDG_DATA_HOME must be absolute; use --install-dir instead");
        }
        return normalize(&path.join("jpx"));
    }
    match dirs::home_dir() {
        Some(home) => normalize(&home.join(".local/share/jpx")),
        None => bail!("cannot find the home directory; use --install-dir"),
    }
}

/// `None` when the directory is missing or empty, `Some(version)` when it holds
/// a managed package. Anything else is an error, so jpx never writes into or
/// deletes from a directory it does not own.
fn inspect_dir(dir: &Path) -> Result<Option<Option<String>>> {
    let info = match fs::symlink_metadata(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => bail!("{}: {e}", dir.display()),
        Ok(info) => info,
    };
    if !info.is_dir() {
        bail!(
            "install directory must be a real directory: {}",
            dir.display()
        );
    }
    if fs::read_dir(dir)?.next().is_none() {
        return Ok(None);
    }
    let marker = dir.join(MARKER);
    let unmanaged = || {
        anyhow::anyhow!(
            "refusing to manage {}: it is not empty and has no {MARKER}; choose another --install-dir",
            dir.display()
        )
    };
    let meta = fs::symlink_metadata(&marker).map_err(|_| unmanaged())?;
    if !meta.is_file() || meta.len() > 16 * 1024 {
        return Err(unmanaged());
    }
    let parsed: Marker = serde_json::from_slice(&fs::read(&marker)?).map_err(|_| unmanaged())?;
    if parsed.format_version != 1 || parsed.managed_by != PLUGIN {
        return Err(unmanaged());
    }
    check_entries(dir, dir)?;
    Ok(Some(Some(parsed.cli_version)))
}

fn allowed(root: &Path) -> Vec<PathBuf> {
    package()
        .into_iter()
        .map(|(name, _)| root.join(name))
        .chain([root.join(MARKER)])
        .collect()
}

/// Reject symlinks and files the package does not contain.
fn check_entries(root: &Path, dir: &Path) -> Result<()> {
    let files = allowed(root);
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            bail!("refusing symlink in managed package: {}", path.display());
        }
        if kind.is_dir() && files.iter().any(|f| f.starts_with(&path)) {
            check_entries(root, &path)?;
        } else if !kind.is_file() || !files.contains(&path) {
            bail!(
                "refusing unexpected entry in managed package: {}",
                path.display()
            );
        }
    }
    Ok(())
}

fn managed_files(dir: &Path) -> Vec<PathBuf> {
    allowed(dir).into_iter().filter(|p| p.is_file()).collect()
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().expect("package path has a parent");
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(
        ".{}.tmp-{}",
        path.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn write_package(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    let marker = Marker {
        format_version: 1,
        managed_by: PLUGIN.into(),
        cli_version: VERSION.into(),
    };
    atomic_write(&dir.join(MARKER), &pretty(&serde_json::to_value(marker)?))?;
    for (name, bytes) in package() {
        atomic_write(&dir.join(name), &bytes)?;
    }
    Ok(())
}

fn remove_package(dir: &Path) -> Result<()> {
    // Re-check ownership immediately before deleting anything.
    if inspect_dir(dir)?.is_none() {
        return Ok(());
    }
    for path in allowed(dir) {
        if path != dir.join(MARKER) && path.is_file() {
            fs::remove_file(&path)?;
        }
    }
    fs::remove_file(dir.join(MARKER))?;
    remove_empty_dirs(dir)?;
    Ok(())
}

/// Remove `dir` and its subdirectories bottom-up, stopping at any that are not empty.
fn remove_empty_dirs(dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            remove_empty_dirs(&entry.path())?;
        }
    }
    if fs::read_dir(dir)?.next().is_none() {
        fs::remove_dir(dir)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Hosts
// ---------------------------------------------------------------------------

fn find_on_path(name: &Path) -> Option<PathBuf> {
    if name.components().count() > 1 {
        return name.is_file().then(|| name.to_owned());
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|dir| {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
        #[cfg(windows)]
        for ext in ["exe", "cmd", "bat"] {
            let candidate = candidate.with_extension(ext);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    })
}

fn resolve_hosts(options: &Options, report: &mut Report) -> Result<Vec<Host>> {
    let mut hosts = Vec::new();
    for (name, explicit) in [
        ("claude", &options.claude_bin),
        ("codex", &options.codex_bin),
    ] {
        let selected = match options.host {
            PluginHost::Both => true,
            PluginHost::Claude => name == "claude",
            PluginHost::Codex => name == "codex",
        };
        if !selected {
            continue;
        }
        let requested = explicit.clone().unwrap_or_else(|| PathBuf::from(name));
        match find_on_path(&requested) {
            Some(bin) => hosts.push(Host { name, bin }),
            None if options.host == PluginHost::Both && explicit.is_none() => {
                report
                    .notes
                    .push(format!("{name} CLI not found on PATH; skipped"));
                report.hosts.push(HostStatus {
                    host: name,
                    executable: None,
                    marketplace: None,
                    plugin: None,
                    error: Some("CLI not found".into()),
                });
            }
            None => bail!(
                "{name} CLI not found: {}; install it, pass --{name}-bin, or choose another --host",
                requested.display()
            ),
        }
    }
    Ok(hosts)
}

fn argv(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|s| s.to_string()).collect()
}

fn dir_str(dir: &Path) -> &str {
    dir.to_str().expect("validated UTF-8 install directory")
}

/// Commands an install may run, in order. Some are skipped depending on what
/// the listing commands report.
fn install_commands(host: &Host, dir: &Path) -> Vec<Vec<String>> {
    let dir = dir_str(dir);
    if host.name == "claude" {
        vec![
            argv(&["plugin", "marketplace", "list", "--json"]),
            argv(&[
                "plugin",
                "marketplace",
                "add",
                dir,
                "--scope",
                "user",
                "--json",
            ]),
            argv(&["plugin", "marketplace", "update", MARKETPLACE, "--json"]),
            argv(&["plugin", "list", "--json"]),
            argv(&["plugin", "install", PLUGIN_ID, "--scope", "user", "--json"]),
            argv(&["plugin", "update", PLUGIN_ID, "--scope", "user", "--json"]),
        ]
    } else {
        vec![
            argv(&["plugin", "marketplace", "list", "--json"]),
            argv(&["plugin", "marketplace", "add", dir, "--json"]),
            argv(&["plugin", "add", PLUGIN_ID, "--json"]),
        ]
    }
}

/// When each of [`install_commands`] runs, for the dry-run plan.
fn install_conditions(host: &Host) -> Vec<Option<&'static str>> {
    if host.name == "claude" {
        vec![
            None,
            Some("if not registered"),
            Some("if already registered"),
            None,
            Some("if not installed"),
            Some("if already installed"),
        ]
    } else {
        vec![None, Some("if not registered"), None]
    }
}

fn uninstall_commands(host: &Host) -> Vec<Vec<String>> {
    if host.name == "claude" {
        vec![
            argv(&[
                "plugin",
                "uninstall",
                PLUGIN_ID,
                "--scope",
                "user",
                "--json",
            ]),
            argv(&["plugin", "marketplace", "remove", MARKETPLACE]),
        ]
    } else {
        vec![
            argv(&["plugin", "remove", PLUGIN_ID]),
            argv(&["plugin", "marketplace", "remove", MARKETPLACE]),
        ]
    }
}

fn planned(host: &Host, args: Vec<String>) -> Step {
    Step {
        host: host.name,
        executable: host.bin.clone(),
        args,
        outcome: "planned",
        exit_code: None,
        stdout: String::new(),
        stderr: String::new(),
        note: None,
    }
}

fn install_host(host: &Host, dir: &Path, report: &mut Report) -> Result<()> {
    let commands = install_commands(host, dir);
    let listing = run_step(host, commands[0].clone(), report)?;
    let marketplace = marketplace_registered(host, &listing, dir)?;
    if host.name == "claude" {
        if marketplace {
            skip(host, commands[1].clone(), "already registered", report);
            // Re-read the manifests so a refreshed package is picked up.
            run_step(host, commands[2].clone(), report)?;
        } else {
            run_step(host, commands[1].clone(), report)?;
            skip(host, commands[2].clone(), "just registered", report);
        }
        let plugins = run_step(host, commands[3].clone(), report)?;
        if plugin_installed(host, &plugins)? {
            skip(host, commands[4].clone(), "already installed", report);
            run_step(host, commands[5].clone(), report)?;
        } else {
            run_step(host, commands[4].clone(), report)?;
            skip(host, commands[5].clone(), "just installed", report);
        }
    } else {
        if marketplace {
            skip(host, commands[1].clone(), "already registered", report);
        } else {
            run_step(host, commands[1].clone(), report)?;
        }
        // Adding again refreshes Codex's cached copy of a local plugin.
        run_step(host, commands[2].clone(), report)?;
    }
    Ok(())
}

fn uninstall_host(host: &Host, dir: &Path, report: &mut Report) -> Result<()> {
    let commands = uninstall_commands(host);
    let plugins = run_step(host, plugin_list_args(host), report)?;
    if plugin_installed(host, &plugins)? {
        run_step(host, commands[0].clone(), report)?;
    } else {
        skip(host, commands[0].clone(), "not installed", report);
    }
    let listing = run_step(
        host,
        argv(&["plugin", "marketplace", "list", "--json"]),
        report,
    )?;
    match marketplace_registered(host, &listing, dir) {
        Ok(true) => {
            run_step(host, commands[1].clone(), report)?;
        }
        Ok(false) => skip(host, commands[1].clone(), "not registered", report),
        Err(error) => bail!("{error:#}; leaving the {MARKETPLACE} registration in place"),
    }
    Ok(())
}

/// Codex also loads its remote catalog when no marketplace is named, which can take minutes.
fn plugin_list_args(host: &Host) -> Vec<String> {
    if host.name == "claude" {
        argv(&["plugin", "list", "--json"])
    } else {
        argv(&["plugin", "list", "--marketplace", MARKETPLACE, "--json"])
    }
}

fn host_status(host: &Host, dir: &Path) -> HostStatus {
    let mut status = HostStatus {
        host: host.name,
        executable: Some(host.bin.clone()),
        marketplace: None,
        plugin: None,
        error: None,
    };
    let result = (|| -> Result<()> {
        let listing = capture(host, &argv(&["plugin", "marketplace", "list", "--json"]))?;
        status.marketplace = Some(marketplace_registered(host, &listing, dir)?);
        let plugins = capture(host, &plugin_list_args(host))?;
        status.plugin = Some(plugin_installed(host, &plugins)?);
        Ok(())
    })();
    if let Err(error) = result {
        status.error = Some(format!("{error:#}"));
    }
    status
}

fn skip(host: &Host, args: Vec<String>, why: &str, report: &mut Report) {
    let mut step = planned(host, args);
    step.outcome = "skipped";
    step.note = Some(why.into());
    report.steps.push(step);
}

/// Run a host command, record it, and fail the action if it did not succeed.
fn run_step(host: &Host, args: Vec<String>, report: &mut Report) -> Result<String> {
    let output = exec(&host.bin, &args);
    let mut step = planned(host, args);
    let ok = output.error.is_none() && output.exit_code == Some(0);
    step.outcome = if ok { "ok" } else { "failed" };
    step.exit_code = output.exit_code;
    step.note = output.error.clone();
    let stdout = output.stdout.clone();
    if !ok {
        step.stdout = output.stdout;
        step.stderr = output.stderr;
    }
    let command = format!("{} {}", host.name, step.args.join(" "));
    report.steps.push(step);
    if !ok {
        bail!("`{command}` failed; earlier steps remain applied");
    }
    Ok(stdout)
}

/// Run a read-only host command for `status`, without recording a step.
fn capture(host: &Host, args: &[String]) -> Result<String> {
    let output = exec(&host.bin, args);
    match (output.error, output.exit_code) {
        (None, Some(0)) => Ok(output.stdout),
        (Some(error), _) => bail!("{} {}: {error}", host.name, args.join(" ")),
        (None, code) => bail!(
            "{} {} exited with {:?}: {}",
            host.name,
            args.join(" "),
            code,
            output.stderr.trim()
        ),
    }
}

fn parse(host: &Host, text: &str, what: &str) -> Result<Value> {
    serde_json::from_str(text)
        .map_err(|_| anyhow::anyhow!("{} {what} listing was not JSON", host.name))
}

/// Whether `jpx-local` is registered, and at `dir`. A registration elsewhere
/// is an error: jpx will not silently repoint or remove another marketplace.
fn marketplace_registered(host: &Host, listing: &str, dir: &Path) -> Result<bool> {
    let value = parse(host, listing, "marketplace")?;
    let (entries, key) = if host.name == "claude" {
        (value.as_array(), "path")
    } else {
        (value.get("marketplaces").and_then(Value::as_array), "root")
    };
    let entries =
        entries.ok_or_else(|| anyhow::anyhow!("unrecognized {} marketplace listing", host.name))?;
    let matches: Vec<&Value> = entries
        .iter()
        .filter(|entry| entry["name"] == MARKETPLACE)
        .collect();
    let Some(entry) = matches.first() else {
        return Ok(false);
    };
    let path = entry[key].as_str().unwrap_or_default();
    let same = |a: &Path, b: &Path| match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    };
    if matches.len() > 1 || !same(Path::new(path), dir) {
        bail!(
            "{} already has a {MARKETPLACE} marketplace at {path}; remove it with `{} plugin marketplace remove {MARKETPLACE}` or pass --install-dir {path}",
            host.name,
            host.name
        );
    }
    Ok(true)
}

fn plugin_installed(host: &Host, listing: &str) -> Result<bool> {
    let value = parse(host, listing, "plugin")?;
    let found = if host.name == "claude" {
        value
            .as_array()
            .ok_or_else(|| anyhow::anyhow!("unrecognized claude plugin listing"))?
            .iter()
            .any(|entry| entry["id"] == PLUGIN_ID && entry["scope"] == "user")
    } else {
        value
            .get("installed")
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow::anyhow!("unrecognized codex plugin listing"))?
            .iter()
            .any(|entry| entry["pluginId"] == PLUGIN_ID)
    };
    Ok(found)
}

struct Output {
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    error: Option<String>,
}

fn read_bounded(reader: Option<impl Read + Send + 'static>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(reader) = reader {
            let _ = reader.take(MAX_OUTPUT).read_to_end(&mut bytes);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}

/// The host command deadline: `$JPX_PLUGIN_TIMEOUT` seconds, else the default.
fn host_timeout() -> Result<Duration> {
    let Some(value) = std::env::var_os(TIMEOUT_ENV) else {
        return Ok(DEFAULT_HOST_TIMEOUT);
    };
    let text = value.to_string_lossy();
    match text.trim().parse::<u64>() {
        Ok(secs) if secs > 0 => Ok(Duration::from_secs(secs)),
        _ => bail!(
            "{TIMEOUT_ENV} must be a whole number of seconds greater than 0, got '{text}'; \
             unset it to use the default of {}s",
            DEFAULT_HOST_TIMEOUT.as_secs()
        ),
    }
}

/// Run `bin args` with no stdin and no shell, a deadline, and bounded output.
fn exec(bin: &Path, args: &[String]) -> Output {
    let timeout = host_timeout().unwrap_or(DEFAULT_HOST_TIMEOUT);
    let mut command = Command::new(bin);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return Output {
                exit_code: None,
                stdout: String::new(),
                stderr: String::new(),
                error: Some(format!("cannot start {}: {error}", bin.display())),
            };
        }
    };
    let stdout = read_bounded(child.stdout.take());
    let stderr = read_bounded(child.stderr.take());
    let deadline = Instant::now() + timeout;
    let mut error = None;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() >= deadline => {
                #[cfg(unix)]
                // SAFETY: signals only the process group created for this child.
                unsafe {
                    libc::kill(-(child.id() as i32), libc::SIGKILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                let secs = timeout.as_secs();
                error = Some(format!(
                    "did not finish within {secs}s and was stopped; the host CLI may be slow \
                     to start. Run the command yourself to check, or allow longer with \
                     {TIMEOUT_ENV}={}",
                    secs * 2
                ));
                break None;
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(e) => {
                error = Some(e.to_string());
                break None;
            }
        }
    };
    Output {
        exit_code: status.and_then(|s| s.code()),
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
        error,
    }
}

// ---------------------------------------------------------------------------
// Output
// ---------------------------------------------------------------------------

fn print_report(report: &Report, json: bool, compact: bool) -> Result<()> {
    if json || compact {
        let text = if compact {
            serde_json::to_string(report)?
        } else {
            serde_json::to_string_pretty(report)?
        };
        println!("{text}");
        return Ok(());
    }
    let mut out = String::new();
    let verb = match report.status {
        "planned" => format!("Plan for --plugin {} (dry run)", report.action),
        "installed" => format!("Installed the jpx {VERSION} plugin"),
        "uninstalled" => "Uninstalled the jpx plugin".to_string(),
        "checked" => "jpx plugin status".to_string(),
        _ => format!("--plugin {} failed", report.action),
    };
    out.push_str(&verb);
    out.push('\n');
    out.push_str(&format!("  package: {}", report.install_dir.display()));
    match &report.installed_version {
        Some(v) => out.push_str(&format!(" (jpx {v})\n")),
        None => out.push_str(" (not installed)\n"),
    }
    if report.status == "planned" && !report.files.is_empty() {
        let verb = if report.action == "install" {
            "write"
        } else {
            "remove"
        };
        out.push_str(&format!("  would {verb} {} files\n", report.files.len()));
    }
    for host in &report.hosts {
        let state = match (&host.error, host.marketplace, host.plugin) {
            (Some(e), _, _) => e.clone(),
            (None, Some(m), Some(p)) => format!(
                "marketplace {}, plugin {}",
                if m { "registered" } else { "not registered" },
                if p { "installed" } else { "not installed" }
            ),
            _ => "unknown".into(),
        };
        out.push_str(&format!("  {}: {state}\n", host.host));
    }
    for step in &report.steps {
        let mark = match step.outcome {
            "ok" => "ok  ",
            "failed" => "FAIL",
            "skipped" => "skip",
            _ => "run ",
        };
        out.push_str(&format!("  {mark} {} {}", step.host, step.args.join(" ")));
        if let Some(note) = &step.note {
            out.push_str(&format!("  ({note})"));
        }
        out.push('\n');
        if step.outcome == "failed" {
            for line in step.stderr.lines().chain(step.stdout.lines()).take(10) {
                out.push_str(&format!("       {line}\n"));
            }
        }
    }
    for note in &report.notes {
        out.push_str(&format!("  note: {note}\n"));
    }
    if let Some(error) = &report.error {
        out.push_str(&format!("  error: {error}\n"));
    }
    if report.status == "failed" {
        eprint!("{out}");
    } else {
        print!("{out}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file under `plugin/jpx` is embedded with identical bytes, so a new
    /// asset cannot be left out of the installed package.
    #[test]
    fn package_embeds_every_source_file() {
        fn walk(dir: &Path, root: &Path, found: &mut Vec<(String, Vec<u8>)>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, root, found);
                } else {
                    let rel = path.strip_prefix(root).unwrap();
                    let name: Vec<_> = rel
                        .components()
                        .map(|c| c.as_os_str().to_str().unwrap().to_owned())
                        .collect();
                    found.push((
                        format!("plugin/jpx/{}", name.join("/")),
                        fs::read(&path).unwrap(),
                    ));
                }
            }
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin/jpx");
        let mut source = Vec::new();
        walk(&root, &root, &mut source);
        source.sort();
        let generated = [
            "plugin/jpx/.claude-plugin/plugin.json",
            "plugin/jpx/.codex-plugin/plugin.json",
        ];
        let mut embedded: Vec<(String, Vec<u8>)> = package()
            .into_iter()
            .filter(|(p, _)| p.starts_with("plugin/jpx/") && !generated.contains(p))
            .map(|(p, b)| (p.to_owned(), b))
            .collect();
        embedded.sort();
        assert_eq!(source, embedded);
    }

    #[test]
    fn native_manifests_carry_the_binary_version() {
        for (path, bytes) in package() {
            if path.ends_with("plugin.json") && path.contains("-plugin/") {
                let value: Value = serde_json::from_slice(&bytes).unwrap();
                assert_eq!(value["version"], VERSION, "{path}");
                assert_eq!(value["name"], PLUGIN, "{path}");
            }
        }
    }

    #[test]
    fn skill_frontmatter_names_the_skill() {
        assert!(SKILL.starts_with("---\nname: jpx\ndescription: "));
    }
}
