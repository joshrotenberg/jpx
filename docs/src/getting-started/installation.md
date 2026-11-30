# Installation

jpx ships as a Docker image, Homebrew formula, prebuilt binaries, and a crate on crates.io.

## Docker (Quickest)

Try jpx instantly without installing anything:

```bash
# Pull the image
docker pull ghcr.io/joshrotenberg/jpx

# Run a query
echo '{"name": "Alice", "age": 30}' | docker run -i ghcr.io/joshrotenberg/jpx 'name'
# "Alice"

# Fetch and transform data from an API
curl -s 'https://hacker-news.firebaseio.com/v0/item/1.json' | \
  docker run -i ghcr.io/joshrotenberg/jpx '{title: title, by: by, score: score}'
# {"by": "pg", "score": 57, "title": "Y Combinator"}
```

Available for `linux/amd64` and `linux/arm64`.

## Homebrew (macOS/Linux)

The easiest way to install jpx on macOS or Linux:

```bash
brew tap joshrotenberg/brew
brew install jpx
```

## Pre-built Binaries

Download pre-built binaries for your platform from the [GitHub Releases](https://github.com/joshrotenberg/jpx/releases) page.

Available platforms:

- macOS (Apple Silicon / arm64)
- macOS (Intel / x86_64)
- Linux (x86_64)
- Windows (x86_64)

## Cargo (crates.io)

If you have Rust installed:

```bash
cargo install jpx
```

## From Source

Clone and build from source:

```bash
git clone https://github.com/joshrotenberg/jpx
cd jpx
cargo install --path crates/jpx
```

### Optional MCP Server

The CLI and MCP server are separate Cargo packages. Run `cargo install jpx-mcp` to install the [MCP server](../mcp/setup.md).

### Optional Agent Setup

Run `jpx --plugin install` to register the jpx skill with Claude Code and Codex. Use `jpx --plugin status` to inspect the installation and `jpx --plugin uninstall` to remove it. The [CLI reference](../cli/commands.md#agent-plugin) describes host selection and dry runs.

Run `jpx --skills` for the offline index, `jpx --skills <topic>` to read a topic, or `jpx --skills search <words>` to find one.

## Verify Installation

Check that jpx is installed correctly:

```bash
jpx --version
```

You should see output like:

```bash
jpx 0.7.0
```

## Shell Completions

Generate shell completions for your shell:

```bash
# Bash
jpx --completions bash > ~/.local/share/bash-completion/completions/jpx

# Zsh
jpx --completions zsh > ~/.zfunc/_jpx

# Fish
jpx --completions fish > ~/.config/fish/completions/jpx.fish

# PowerShell
jpx --completions powershell > jpx.ps1
```
