# Agents

jpx is designed to be called by coding agents such as Claude Code and Codex
from the shell. This page covers why the CLI is the interface for agents, how
to install the jpx plugin, and where agents find instructions.

## Why the CLI

Piping a command's output through jpx keeps the JSON document out of the
agent's context. Only the query result comes back:

```bash
gh pr list --json number,title,author | jpx '[].{n: number, who: author.login}'
```

An MCP tool would need the document in the request, so the agent would read
it and then write it out again. The [MCP server](../mcp/overview.md) is for
hosts that have no shell, such as Claude Desktop chat, where the data is
already in the conversation.

## Install the Plugin

The jpx plugin is a single skill that tells an agent when to use jpx and points
it at the instructions built into the binary. It starts no server and needs
`jpx` on `PATH`.

```bash
jpx --plugin install --dry-run   # show the files and host commands
jpx --plugin install             # Claude Code and Codex
jpx --plugin install --host claude
jpx --plugin status
jpx --plugin uninstall
```

`install` writes the package and a local marketplace named `jpx-local` to
`$XDG_DATA_HOME/jpx` (default `~/.local/share/jpx`) and registers it with each
host's own CLI. With the default `--host both`, a host whose CLI is not on
`PATH` is skipped. Reload plugins or start a new host session afterward. After
upgrading jpx, run `jpx --plugin install` again to refresh the package; `status`
reports when the installed package is older than the binary. The
[CLI reference](../cli/commands.md#agent-plugin) lists every option.

## Instructions in the Binary

`jpx --skills` prints a short index of conventions and topics. Each topic is a
complete skill in `SKILL.md` format, matched to the installed version, and its
examples run in jpx's CI with their documented output:

```bash
jpx --skills                      # index
jpx --skills pipelines            # one topic
jpx --skills search csv           # find a topic by keyword
jpx --skills pipelines --json     # JSON, with the Markdown in "content"
```

| Topic | Covers |
|-------|--------|
| `pipelines` | JSON from commands and files, NDJSON, text lines, shell loops |
| `query-libraries` | Named queries in `.jpx` files |
| `shell-quoting` | Backticks, `$variables`, quotes, `--arg` and `--argjson` |
| `output-tables` | Tables, CSV, and TSV; choosing columns |
| `debugging-queries` | Queries that return `[]` or nothing; field names and types |
| `large-documents` | `--cache`, `--schema`, and `--from` |

A topic's output can be saved as a skill directly:

```bash
mkdir -p skills/jpx-pipelines
jpx --skills pipelines > skills/jpx-pipelines/SKILL.md
```

## Large Documents

For a response too big to print, save it once, read its schema, and query only
what is needed. [Large Documents](./large-documents.md) shows the workflow.
