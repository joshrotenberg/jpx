# CLI Reference

Complete reference for every jpx command-line option, environment variable, and exit code.

## Synopsis

```bash
jpx [OPTIONS] [EXPRESSIONS]...
```

## Arguments

| Argument | Description |
|----------|-------------|
| `[EXPRESSIONS]...` | JMESPath expression(s) to evaluate (multiple are chained as a pipeline) |

## Options

### Offline Agent Instructions

`jpx --skills` prints a small index. `jpx --skills <topic>` prints a complete,
installable `SKILL.md` whose examples are run in CI with their documented
output. Shipped topics:

| Topic | Covers |
|-------|--------|
| `pipelines` | Filtering, reshaping and counting JSON from commands and files; NDJSON with `--stream` and `-s`; `-R` text input; `-l -r` lines for shell loops; `-x` conditionals; `--per-file`; `json_decode` |
| `query-libraries` | Creating, validating and running `.jpx` query libraries |
| `shell-quoting` | Single-quoting expressions, `--arg` and `--argjson` for shell values, string literals and apostrophes, quoted keys, moving long expressions into `.jpx` files |
| `output-tables` | `-t`, `--csv` and `--tsv`; choosing and ordering columns with `--columns`; table styles; uneven rows and array cells |
| `debugging-queries` | Why a query returns `[]` or nothing; `--schema`, `--paths --distinct --types`, `--stats`, `type()`, `-x`; flattening; parse errors; `--explain` |
| `large-documents` | Saving output once with `--cache`, reading its schema with `--schema`, querying it with `--from`; narrowing schemas; NDJSON and many files; cache housekeeping |

The assets are embedded in the binary: a copied binary works offline from an
empty directory. Skills return before reading stdin, input files, configuration,
or initializing the query engine. Save a topic's stdout as
`jpx-<topic>/SKILL.md` in your agent's supported skill directory.

| Option | Skills output |
|--------|---------------|
| `--skills [TOPIC]` | Exact Markdown (index when no topic is supplied) |
| `--skills search <QUERY>` | Topics whose name or description mentions a query word, best match first |
| `--skills [TOPIC] --json` | Pretty JSON |
| `--skills [TOPIC] -c` | Compact JSON; also works with `--json` |

JSON contains `content` (the exact Markdown) and either `topics` (an array of
topic names for the index) or `topic` (the selected name). Search JSON contains
`query` and `matches`, an array of `{topic, description}`; no match is an empty
array, not an error. Only explicit flags
select the format; `JPX_COMPACT` and config defaults do not affect skills output.
Other query, execution, and output flags conflict with `--skills`; use shell
redirection to save the output. Unknown topics point back to `--skills`.

`--json` is supported only with `--skills` and `--plugin`. For ordinary queries,
omit `--json`: JSON is already the default, and `-c` retains its usual
compact-output behavior.

### Agent Plugin

`jpx --plugin` installs a skills-only plugin for Claude Code and Codex. Its one
skill tells an agent when to use jpx and points it at `jpx --skills`. No MCP
server is started, and `jpx` must stay on PATH.

```bash
jpx --plugin install --dry-run   # show files and host commands, change nothing
jpx --plugin install             # both hosts; a host whose CLI is missing is skipped
jpx --plugin status
jpx --plugin uninstall
```

`install` writes the package and a local marketplace named `jpx-local` to
`$XDG_DATA_HOME/jpx` (default `~/.local/share/jpx`), then registers it with
`claude plugin ...` and `codex plugin ...`, run without a shell. Running it
again from a newer binary refreshes the package and the host copies. The
plugin version is the binary's version. `uninstall` removes the registrations
and the managed files. jpx refuses a non-empty directory it did not create and
a `jpx-local` marketplace registered at another path.

Each host command is stopped if it runs longer than 180 seconds. A host CLI
can be slow to start (Codex can take over a minute to list plugins); set
`JPX_PLUGIN_TIMEOUT` to a number of seconds to wait longer, for example
`JPX_PLUGIN_TIMEOUT=300 jpx --plugin status`.

| Option | Description |
|--------|-------------|
| `--plugin <install\|uninstall\|status>` | Action |
| `--host <both\|claude\|codex>` | Hosts to manage (default `both`); a host named explicitly must be installed |
| `--dry-run` | Plan `install` or `uninstall` without writing files or running host commands |
| `--install-dir <DIR>` | Package directory |
| `--claude-bin <PATH>`, `--codex-bin <PATH>` | Host executables, for a nonstandard installation |
| `--json`, `-c` | Report as pretty or compact JSON |

Reload plugins or start a new host session after installing.

### Input/Output

| Option | Description |
|--------|-------------|
| `-e, --expression <EXPR>` | Expression(s) to evaluate (can be repeated) |
| `-Q, --query-file <FILE>` | Read JMESPath expression from file (supports `.jpx` libraries with colon syntax: `file.jpx:query-name`) |
| `--query <NAME>` | Select a named query from a `.jpx` library |
| `--list-queries` | List all queries in a `.jpx` library file |
| `--check` | Validate all queries in a `.jpx` library without running |
| `--arg <NAME> <VALUE>` | Bind a string variable as `$NAME` (repeatable) |
| `--argjson <NAME> <JSON>` | Bind a JSON value as `$NAME` (repeatable) |
| `-f, --file <FILE>` | Input JSON file; repeat with `--per-file` |
| `--per-file` | Evaluate independently per file; exposes the path as `$file` |
| `-o, --output <FILE>` | Output file (writes to stdout if not provided) |
| `-n, --null-input` | Don't read input, use null as input value |
| `-s, --slurp` | Read all inputs into an array |
| `-R, --raw-input` | Read input lines as strings instead of parsing JSON |
| `--stream, --each` | Stream mode - process input line by line (for NDJSON/JSON Lines) |
| `--unbuffered` | Flush output after every streamed record |

### Output Format

| Option | Description |
|--------|-------------|
| `-r, --raw` | Output raw strings without quotes |
| `-j, --join-output` | Raw output without trailing newlines |
| `-c, --compact` | Compact output (no pretty printing) |
| `--indent <N>` | Use 0–8 spaces for pretty-printed JSON indentation |
| `--tab` | Use tabs for pretty-printed JSON indentation |
| `-S, --sort-keys` | Sort object keys alphabetically |
| `-y, --yaml` | Output as YAML |
| `--toml` | Output as TOML |
| `--csv` | Output as CSV (comma-separated values) |
| `--tsv` | Output as TSV (tab-separated values) |
| `-l, --lines` | Output one JSON value per line; with `-r`, strings print without quotes |
| `-t, --table` | Output as a formatted table (for arrays of objects) |
| `--table-style <STYLE>` | `unicode` (default), `ascii`, `markdown`, `plain`, `rounded`, `sharp`, or `modern` |
| `--columns <NAMES>` | Select and order comma-separated table, CSV, or TSV columns; dot notation selects nested fields |
| `--color <MODE>` | Colorize output: `auto`, `always`, `never` |
| `--parquet` | Write Parquet output; requires the `parquet` feature and `--output` |

See [Output Formats](./output-formats.md) for detailed examples.

### Modes

| Option | Description |
|--------|-------------|
| `--strict` | Standard JMESPath functions and comparison semantics |
| `-v, --verbose` | Show expression details and timing |
| `-q, --quiet` | Suppress informational messages and warnings about skipped records. Fatal errors still go to stderr. |
| `-x, --exit-status` | Exit 1 when the result is false or null |

In strict mode, `<`, `<=`, `>` and `>=` compare numbers only. Other operand
types produce null, as required by the [JMESPath specification](https://jmespath.org/specification.html#ordering-operators).
String equality and standard string-sorting functions remain available.
Default mode retains lexicographic string ordering.

### JSON Patch Operations

| Option | Description |
|--------|-------------|
| `--diff <SOURCE> <TARGET>` | Generate JSON Patch (RFC 6902) from two files |
| `--patch <PATCH_FILE>` | Apply JSON Patch (RFC 6902) to input |
| `--merge <MERGE_FILE>` | Apply JSON Merge Patch (RFC 7396) to input |

### Data Analysis

| Option | Description |
|--------|-------------|
| `--schema` | Print the JSON Schema of the input, or of the expression's result, merged across every array element (and across lines with `--stream`, files with `--per-file`) |
| `--cache` | Save the input to the jpx cache under a content handle; print the handle, or report it on stderr when other output is requested |
| `--from <HANDLE>` | Read input from a cached document (full handle or a unique prefix of 4+ digits) |
| `--cache-list` | List cached documents: handle, size, last use, path |
| `--cache-clean` | Remove every cached document |
| `--stats` | Show statistics about the input, or the expression result |
| `--paths` | List all paths in the input, or the expression result |
| `--types` | Show types alongside paths (use with `--paths`) |
| `--values` | Show values alongside paths (use with `--paths`) |
| `--distinct` | List each path once, with `[]` for array indices and `*` for map keys (use with `--paths`) |

Cache handles contain 12 lowercase hexadecimal digits. A unique prefix of at least four digits also works with `--from`. Writing a new entry prunes entries unused for more than seven days, then removes the least recently used entries until the cache fits within 1 GiB. The new entry is always kept.

### Benchmarking

| Option | Description |
|--------|-------------|
| `--bench [N]` | Benchmark expression performance (default: 100 iterations) |
| `--warmup <N>` | Number of warmup iterations before benchmarking (default: 5) |

### Function Discovery

| Option | Description |
|--------|-------------|
| `--list-functions` | List all available functions |
| `--cheatsheet` | Print a concise JMESPath and jpx quick reference |
| `--list-category <NAME>` | List functions in a specific category |
| `--describe <FUNCTION>` | Show detailed info for a function |
| `--search <QUERY>` | Search functions by name, keyword, or task, ranked by relevance |
| `--similar <FUNCTION>` | Find functions similar to the specified function |

### Debugging

| Option | Description |
|--------|-------------|
| `--explain` | Show how an expression is parsed (AST) |
| `--debug` | Show diagnostic information for troubleshooting |

### Interactive Mode

| Option | Description |
|--------|-------------|
| `--repl` | Start interactive REPL mode |
| `--demo <NAME>` | Start the REPL with a demo dataset |
| `--no-history` | Do not load, record, or save REPL history |

Pass `-f/--file` to load initial REPL data. Redirected standard input is always
treated as the REPL command stream, which keeps scripted sessions predictable:

```bash
printf 'users[*].name\n.exit\n' | jpx --repl -f data.json --no-history
```

The available demos are `users`, `geo`, `text`, `datetime`, `ecommerce`,
`timeseries`, `logs`, and `inventory`. Inside the REPL, `.load` accepts quoted
paths such as `.load "fixtures/user data.json"`.

Use `.history [count]` to list recent queries and commands, oldest first. It
shows the last 20 entries by default; `count` must be a whole number from 1 to
100. History is bounded to the most recent 100 entries, so fewer than `count`
entries may be shown. History loaded from earlier sessions
is included, multiline queries appear as a single joined entry, and neither
`.history` itself nor an immediately repeated entry is recorded. Under
`--no-history` the command explains that history is disabled.

Entry numbers are one-based and last for the current REPL session: loaded
entries are numbered from 1 at startup, and an entry keeps its number even as
older entries are dropped to stay within the limit. Numbers are not saved, so a
new session numbers its loaded history from 1 again.

### Other

| Option | Description |
|--------|-------------|
| `--completions <SHELL>` | Generate shell completions (`bash`, `zsh`, `fish`, `powershell`, `elvish`) |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

## Environment Variables

| Variable | Description |
|----------|-------------|
| `JPX_VERBOSE=1` | Enable verbose mode |
| `JPX_QUIET=1` | Enable quiet mode |
| `JPX_STRICT=1` | Enable strict mode |
| `JPX_RAW=1` | Output raw strings |
| `JPX_COMPACT=1` | Compact output |
| `JPX_CONFIG=<PATH>` | Use a specific configuration file |
| `JPX_CACHE_DIR=<PATH>` | Cache directory. Defaults to `$XDG_CACHE_HOME/jpx` if set, otherwise `~/.cache/jpx`. |

Environment variables are overridden by command-line flags.
Without an explicit config file, the CLI looks for `jpx/config.toml` under the platform config directory (by default `~/.config` on Linux and `~/Library/Application Support` on macOS), then checks `~/.jpxrc`.
Run `jpx --help` for parser-enforced conflicts and the current detailed help.

## Quick Examples

A few examples showing common flag combinations. For comprehensive examples, see:

- [Input and Output](./input-output.md) - reading input, writing output, and multiple files
- [Examples](./examples.md) - task-oriented examples
- [Output Formats](./output-formats.md) - tables, CSV, YAML
- [Query Files](./query-files.md) - reusable query libraries

```bash
# Query a file, raw output for scripting
jpx -r 'config.api_key' -f settings.json

# Chain expressions, table output
jpx 'users' '[?active]' -t -f data.json

# Stream NDJSON, keep error records (each line is an object, so use if(),
# not an array filter; null results are skipped)
cat logs.ndjson | jpx --stream "if(level == 'error', @, \`null\`)"

# Analyze structure before querying
jpx --paths --types -f data.json

# Find functions by keyword
jpx --search unique

# Run a named query from a library
jpx -Q queries.jpx:active-users -f data.json
```

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Evaluation or input error, or a false or null result under `-x` |
| 2 | Invalid command-line usage |
