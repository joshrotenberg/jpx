# AGENTS.md

Instructions for AI coding agents working on the jpx project.

## Agent Skills

This project includes [Agent Skills](https://agentskills.io/) in the `skills/` directory for in-depth guidance on specific topics:

| Skill | When to use |
|-------|-------------|
| [`jmespath-query`](skills/jmespath-query/SKILL.md) | Writing JMESPath expressions (syntax, patterns, built-in functions) |
| [`jpx-functions`](skills/jpx-functions/SKILL.md) | Using the 470+ extension functions (signatures, categories, examples) |
| [`jpx-cli`](skills/jpx-cli/SKILL.md) | Using the jpx CLI (output formats, streaming, pipelines, REPL) |
| [`jpx-mcp`](skills/jpx-mcp/SKILL.md) | Using the jpx MCP server (23 tools, for hosts without a shell) |

Each skill has a SKILL.md overview and a `references/` directory with detailed docs loaded on demand.

The `jpx` binary also embeds an offline guide: run `jpx --skills` for the index and `jpx --skills query-libraries` for the query-library topic.

## Project overview

jpx is a JMESPath CLI and toolchain with 470+ extension functions.
Written in Rust (edition 2024, rust-version 1.95), dual-licensed MIT/Apache-2.0.

### Workspace crates

| Crate | Path | Description |
|---|---|---|
| `jpx` | `crates/jpx/` | CLI with REPL, streaming, multiple output formats (JSON, YAML, CSV, TSV, table) |
| `jpx-core` | `crates/jpx-core/` | From-scratch JMESPath parser and interpreter, 490+ functions across 33 categories |
| `jpx-engine` | `crates/jpx-engine/` | Query engine, introspection, BM25 discovery index, config |
| `jpx-mcp` | `crates/jpx-mcp/` | MCP server (23 tools) built on `tower-mcp` |
| `python` | `python/` | Python bindings via PyO3 (`jpx` on PyPI) |

## Error messages are a contract

**Every user-facing error must carry the corrective action, not just the diagnosis.**

This is a design constraint, not a style preference, and it is enforced by
`crates/jpx/tests/error_contract.rs`. A message that regresses from prescriptive
to generic fails CI the same way a broken feature does.

The bar:

| | |
|---|---|
| Fails | `Parse error at line 3` |
| Passes | `No queries found. Use '-- :name <query-name>' to define queries.` |

The difference is that the second one can be acted on without opening the docs.
A reader who has never seen a `.jpx` file learns the syntax from the failure.

Concretely, an error should do at least one of:

- **Teach the syntax.** `Use '-- :name <query-name>' to define queries.`
- **Name the valid options.** `Query 'missing' not found in queries.jpx. Available queries: good`
- **Suggest near-misses.** `Unknown function: lenght` followed by `Did you mean? length, lighten, flatten`
- **Point at the workaround.** `With -Q/--query-file, a positional argument must be an existing input file. Check the path or pass it explicitly with -f/--file.`
- **State the constraint that was violated,** where that implies the fix. `Invalid slice: step cannot be 0`

This matters most for agent callers. A prescriptive error costs a few hundred
tokens on the failure path only; documentation costs thousands on every
invocation. Errors that teach are what make the tool operable with no docs in
context, and a wrong call recoverable in one step rather than three.

When adding an error path, add a case to `error_contract.rs` alongside it.

## Build and test

```bash
# Full test suite (2500+ tests)
cargo test --workspace

# With all features
cargo test --workspace --all-features

# Clippy
cargo clippy --workspace --all-targets -- -D warnings

# Build CLI with optional features
cargo build -p jpx --features let-expr
cargo build -p jpx --features parquet
```

### Feature flags

- `let-expr` — JEP-18 let expressions (`let $var = expr in body`)
- `extensions` — all 470+ extension functions (default on for jpx-core)
- `parquet` — Parquet file input support (CLI only)
- `arrow` — Arrow array support (jpx-engine)
- `schema` — JSON Schema generation via schemars (jpx-engine, for MCP)

### Validate query files

```bash
jpx -Q examples/earthquakes.jpx --check
```

## JMESPath syntax guide

This section covers the most common syntax mistakes AI agents make when writing JMESPath expressions for jpx.

### Literal values use backtick-quoted JSON

Literals are backtick-delimited and must contain valid JSON inside:

```
`42`          — number
`"hello"`     — string (NOT `hello` — that's invalid JSON)
`true`        — boolean
`null`        — null
`[1, 2, 3]`  — array
```

The most common mistake is writing `` `hello` `` instead of `` `"hello"` `` for string literals.

### Single-quoted strings are raw strings

Single quotes produce raw strings, mainly used as function arguments:

```
upper('hello')                     — raw string arg
split(place, ', ')                 — delimiter arg
format_date(ts, '%Y-%m-%d')       — format string arg
```

### Filter comparisons use backtick literals

```
items[?price > `10`]               — number comparison
items[?status == `"active"`]       — string comparison (backtick + JSON string)
items[?enabled == `true`]          — boolean comparison
```

### Expref (&) arguments

Functions that key on a field use expression references, matching the JMESPath spec:

```
sort_by(arr, &name)       — expref (standard JMESPath)
group_by(arr, &name)      — expref (preferred)
group_by(arr, 'name')     — string key (legacy, still works)
```

Check function signatures with `jpx --describe <function>` or the MCP `describe` tool.

### Let expressions (JEP-18)

```
let $x = expr1, $y = expr2 in body
```

When projecting over a let-bound variable, use flatten `[]` not wildcard `[*]`:

```
let $items = data[*].name in sort($items[])     — correct
let $items = data[*].name in sort($items[*])    — fails
```

### Epoch timestamp conversion

USGS and many APIs use millisecond epoch timestamps. jpx datetime functions expect seconds:

```
format_date(divide(properties.time, `1000`), '%b %d %H:%M')
from_epoch(divide(timestamp, `1000`))
```

`format_date(epoch_seconds, format_string)` formats directly — no need to call `from_epoch` first.

### group_by returns an object

`group_by(array, 'key')` returns `{key1: [...], key2: [...]}`. Use `items()` to iterate:

```
group_by(arr, 'region') | items(@) | [*].{region: [0], count: length([1])}
```

## Function discovery

jpx has 490+ functions across 33 categories. Never guess function names -- discover them:

```bash
# Search by keyword (BM25 full-text search)
jpx --search "distance"
jpx --search "hash"

# Detailed docs for a specific function
jpx --describe geo_distance_km
jpx --describe format_date

# List all functions in a category
jpx --list-category datetime
```

### MCP equivalents

When using the jpx MCP server, the same discovery is available via tools:

- `search` — find functions by keyword
- `describe` — get function signature, description, and example
- `functions` — list functions, optionally filtered by category
- `categories` — list all 33 categories
- `similar` — find functions related to a given function

Always use `describe` to check a function's exact signature before using it.

## MCP server tools

The MCP server exposes 23 tools for hosts without a shell. Where a shell is available, use the jpx CLI so the document does not pass through the conversation. Key patterns:

- **`evaluate`** / **`evaluate_file`**: run a JMESPath expression against JSON text or a file
- **`batch_evaluate`**: run multiple expressions against the same JSON text
- **`evaluate_json`** (`input`, `expression`) / **`batch_evaluate_json`** (`input`, `expressions`): evaluate against a native JSON value (see below)
- **`validate`** — check expression syntax without executing
- **`explain`** — break down an expression into steps
- **`stats`** / **`paths`** / **`keys`** / **`inspect`**: analyze JSON structure before querying; `inspect` bounds traversal and output
- **`diff`** / **`patch`** / **`merge`** — JSON Patch (RFC 6902) and Merge Patch (RFC 7396)

### Native JSON evaluation

`evaluate_json` and `batch_evaluate_json` take a native JSON value instead of encoded JSON text:

- Arguments must be a JSON object with exactly the named fields: required `input` plus `expression` (string) or `expressions` (array of strings). Positional arrays and unknown fields such as `input_text` or `file_path` are errors.
- `input` may be any JSON value. Explicit `"input": null` is valid; omitting `input` is an error.
- String inputs stay literal: `"input": "[1,2]"` is a string, not a parsed array. Use `evaluate`/`batch_evaluate` for JSON text.
- Success returns `{"schema_version": 1, "result": ...}` or `{"schema_version": 1, "results": [...]}` as `structuredContent`, with equivalent JSON text.
- Batch results keep expression order. Each entry has `expression` and exactly one of `result` or `error`; a batch with some failing expressions still succeeds.
- Limits: 50 MiB of compact serialized UTF-8 `input` and at most 1000 expressions per batch. Output size and evaluation allocations are not bounded.
- Invalid requests, limit violations, and single-expression failures return `isError: true` with corrective text and no `structuredContent`.

### Workflow for exploring unfamiliar JSON

1. Use `stats` to understand the shape (type, size, depth, field frequency)
2. Use `inspect` for a bounded preview, or `paths`/`keys` to see available fields
3. Use `evaluate` to run exploratory queries

## Query files (.jpx)

Named query libraries are plain text files with this format:

```
-- :name my-query
-- :desc Description of what this query does
expression_here

-- :name another-query
-- :desc Another description
another_expression
```

Run with: `jpx -Q file.jpx:query-name -f data.json`

Validate all queries: `jpx -Q file.jpx --check`

List queries: `jpx -Q file.jpx --list-queries`

## Code conventions

- Commit messages: concise, imperative, focused on "why" not "what"
- PRs: short title (under 70 chars), bulleted summary + test plan in body
- Tests: add tests for new functions and bug fixes; run full suite before PRing
- Docs: mdbook site in `docs/` (`book.toml`, pages and `SUMMARY.md` in `docs/src/`); build with `mdbook build docs` and check links with `python3 docs/check_links.py docs/book`; lint with `mdbook-lint lint -c .mdbook-lint.toml docs/src`; regenerate the function reference with `python3 docs/generate_function_docs.py`
- CI skips Rust/Python jobs for docs-only changes (paths filter on `.md`, `docs/**`)

### User-facing errors are an interface

Errors should identify the failure and give the caller a concrete recovery
action whenever one is known. Preserve important wording with exact or focused
assertions, especially for CLI argument conflicts, malformed query libraries,
unknown named queries, unknown functions, and expression type errors. Avoid
turning a prescriptive error into a generic one without treating that as a
user-visible behavior change.

## CLI output formats

The CLI supports multiple output formats — useful for demos and data export:

```bash
jpx 'expr' -f data.json          # Pretty-printed JSON (default)
jpx 'expr' -f data.json -c       # Compact JSON
jpx 'expr' -f data.json -t       # Table (arrays of objects)
jpx 'expr' -f data.json --csv    # CSV
jpx 'expr' -f data.json --tsv    # TSV
jpx 'expr' -f data.json -y       # YAML
jpx 'expr' -f data.json -r       # Raw string (no quotes)
jpx 'expr' -f data.json -l       # One JSON value per line (NDJSON)
```
