# AGENTS.md

Instructions for AI coding agents working on the jpx project. `CLAUDE.md` imports this file, so Claude Code and other agents read the same instructions.

jpx is a JMESPath CLI, engine, MCP server, and Python bindings, with 498 functions: the 26 JMESPath built-ins plus 472 extensions, in 33 categories.

- **GitHub:** https://github.com/joshrotenberg/jpx
- **Docs:** https://joshrotenberg.github.io/jpx/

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

Written in Rust (edition 2024, rust-version 1.95, resolver 3), dual-licensed MIT/Apache-2.0. The default workspace member is `crates/jpx`.

### Workspace crates

| Crate | Path | Published | Description |
|---|---|---|---|
| `jpx` | `crates/jpx/` | crates.io, Homebrew, binaries | CLI with REPL, streaming, multiple output formats (JSON, YAML, TOML, CSV, TSV, table) |
| `jpx-core` | `crates/jpx-core/` | crates.io | From-scratch JMESPath parser and interpreter, plus all extension functions |
| `jpx-engine` | `crates/jpx-engine/` | crates.io | Query engine, introspection, BM25 discovery index, config |
| `jpx-mcp` | `crates/jpx-mcp/` | crates.io, GHCR | MCP server (23 tools) built on `tower-mcp` |
| `jpx-python` | `python/` | PyPI (as `jpx`) | Python bindings via PyO3/maturin |

The four Rust crates share one version (release-plz `version_group = "jpx"`); check the workspace `Cargo.toml` for the current one. `jpx-python` is versioned and released separately.

### Dependency chain

```
jpx-core -> jpx-engine -> jpx (CLI)
                       -> jpx-mcp (MCP server)
                       -> jpx-python (Python bindings)
```

## Workflow

**issue -> plan -> branch -> work -> add/commit -> PR**

1. Create or reference a GitHub issue
2. Plan the approach (use plan mode for non-trivial changes)
3. Create a feature branch BEFORE making changes: `git checkout -b type/description`
4. Do the work
5. Stage specific files and commit with conventional commits
6. Push and create a PR referencing the issue
7. Do NOT merge PRs; the maintainer handles that

Branch prefixes: `feat/`, `fix/`, `docs/`, `refactor/`, `test/`, `ci/`, `chore/`.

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

# jpx-core compliance tests
cargo test -p jpx-core --test compliance --all-features

# Formatting
cargo fmt --all -- --check

# Clippy
cargo clippy --workspace --all-targets -- -D warnings

# Build CLI with optional features
cargo build -p jpx --features parquet

# Python bindings
cd python && python -m venv .venv && source .venv/bin/activate
pip install maturin pytest && maturin develop && pytest tests/ -v
```

The workspace build enables serde_json `preserve_order`, but `cargo test -p jpx` alone does not, so object keys come out sorted there. Tests and documented examples must not depend on key order: sort keys (`-S`) or write input keys in alphabetical order. The examples in `crates/jpx/skills/*/SKILL.md` are executed by `crates/jpx/tests/cli_skills.rs` and must match their documented output exactly.

### Feature flags

- `let-expr`: JEP-18 let expressions (`let $var = expr in body`). On by default in jpx-core and jpx-mcp, and forwarded `jpx-core/let-expr -> jpx-engine/let-expr -> jpx/let-expr, jpx-mcp/let-expr`.
- `extensions`: all extension functions (on by default in jpx-core)
- `parquet`: Parquet file input support (CLI only)
- `arrow`: Arrow array support (jpx-engine)
- `schema`: JSON Schema generation via schemars (jpx-engine, for MCP)

Because jpx-core's defaults are `["extensions", "let-expr"]`, the `Let`/`VariableRef` AST variants are always present. Do NOT use `#[cfg(feature = "let-expr")]` on match arms in jpx-engine or the jpx CLI.

### Validate query files

```bash
jpx -Q examples/earthquakes.jpx --check
```

## Architecture

### jpx-core

The core JMESPath implementation. Replaces the upstream unmaintained `jmespath` crate.

- Uses `serde_json::Value` natively (no Variable/Rcvar conversion)
- `functions.toml` is the single source of truth for function metadata
- `build.rs` generates compliance tests, registry code, docs, module docs, and examples from it
- Expref handling via side channel: `Context::expref_table` stores ASTs, and sentinel `__jpx_expref__` values carry IDs
- `schema.rs` infers JSON Schema from documents (used by the CLI's `--schema`)

**Key modules:** `parser.rs`, `lexer.rs`, `interpreter.rs`, `ast.rs`, `runtime.rs`, `registry.rs`, `value_ext.rs`, `schema.rs`, `query_library.rs` (`.jpx` named-query file parser), `functions/mod.rs` (`Function` trait, `ArgumentType`), `extensions/` (one file per category; `uuid` shares `ids.rs`)

### jpx-engine

Protocol-agnostic query engine wrapping jpx-core.

- Single, batch, and streaming evaluation
- Function introspection (search, describe, similar) with BM25 ranking; `search_registry` is shared with the CLI
- Query store (session-scoped named queries)
- JSON utilities (format, diff, patch, merge, stats, paths, bounded inspect)
- Configuration via `jpx.toml` with layered discovery (cwd, then home, then XDG)
- Optional Apache Arrow support

**Key modules:** `lib.rs` (JpxEngine), `eval.rs`, `introspection.rs`, `bm25.rs`, `discovery.rs`, `query_store.rs`, `config.rs`, `json_utils.rs`, `inspect.rs`, `explain.rs`, `arrow.rs`

### jpx CLI

- Expression modes: positional args, `-e` flags, query files (`.jpx` via `-Q`)
- Input: JSON files, stdin, NDJSON streaming, `--slurp`, `--null-input`, `--raw-input`/`-R`
- Output: JSON, YAML, TOML, CSV, TSV, table, raw, Parquet (optional); `--indent N`, `--tab`, `--join-output`/`-j`
- Variables: `--arg`, `--argjson`
- Structure: `--schema`, `--stats`, `--paths` (with `--distinct`, `--types`, `--values`); all three describe the expression's result
- Large documents: `--cache` saves input and prints a handle, `--from <handle>` reads it back, `--cache-list`, `--cache-clean`
- Operations: `--diff`, `--patch`, `--merge`
- Discovery: `--list-functions`, `--describe`, `--search`, `--similar`, `--cheatsheet`
- Shell scripting: `--exit-status`/`-x`, clean SIGPIPE termination
- REPL: `--repl` with history
- Agents: `--skills [topic]` (embedded SKILL.md topics in `crates/jpx/skills/`), `--plugin install|uninstall|status` (skills-only Claude Code/Codex plugin; package in `crates/jpx/plugin/jpx/`, version stamped from the binary)
- Benchmarking: `--bench N`
- Does NOT use `JpxEngine.evaluate()` for its main path; it calls `runtime.compile()` and `expr.search()` directly

**Key modules:** `main.rs`, `args.rs` (clap), `input.rs`, `output.rs`, `cache.rs`, `stats.rs`, `repl.rs`, `streaming.rs`, `explain.rs`, `discovery.rs`, `ops.rs`, `query_library.rs`, `parquet_support.rs`, `skills.rs`, `plugin.rs`, `bench.rs`

### jpx-mcp

MCP server exposing 23 tools via tower-mcp:

- Evaluation (7): `evaluate`, `evaluate_file`, `evaluate_json`, `batch_evaluate`, `batch_evaluate_json`, `validate`, `explain`
- Introspection (7): `functions`, `categories`, `describe`, `batch_describe`, `search`, `similar`, `suggest_function`
- JSON utilities (8): `format`, `diff`, `patch`, `merge`, `stats`, `paths`, `keys`, `inspect`
- Engine info (1): `engine_info`

**Key files:** `lib.rs` (`build_router`, `build_router_with_file_access`), `tools.rs` (tool implementations), `tools/typed_json.rs` (`evaluate_json`, `batch_evaluate_json`), `filesystem.rs` (file access policy for `evaluate_file`), `main.rs` (binary)

### Python bindings

- Module-level functions: `search()`, `compile()`, `validate()`, `list_functions()`, `list_categories()`, `describe()`
- `CompiledExpression` class for reuse
- `JpxEngine` class wrapping the full engine (evaluation, introspection, JSON utils, query store)

**Key files:** `python/src/lib.rs` (all bindings), `python/python/jpx/__init__.py` (module wrapper), `python/tests/test_jpx.py`

## Key patterns

### Adding new AST nodes to jpx-core

Update ALL match-exhaustive functions in:
1. `crates/jpx-engine/src/explain.rs`: `walk_ast`, `ast_depth`, `count_functions`, `uses_filter`, `has_let_nodes`, `quoted_comparison_fields`
2. `crates/jpx/src/explain.rs`: `print_ast`

### Adding new extension functions

1. Add the function definition to `crates/jpx-core/functions.toml`
2. Implement it in the appropriate `crates/jpx-core/src/extensions/<category>.rs`
3. `register_if_enabled()` only registers functions whose names are in the `enabled` HashSet (populated from functions.toml)

### jpx-core runtime setup

```rust
let mut runtime = jpx_core::Runtime::new();
runtime.register_builtin_functions();  // 26 spec functions
let mut registry = jpx_core::FunctionRegistry::new();
registry.register_all();  // loads functions.toml entries
registry.apply(&mut runtime);  // registers enabled extension functions
```

### Expression functions

Use native expref syntax, not string-based:

```
filter_expr(&(@ > `3`), @)     -- correct
filter_expr('@ > `3`', @)      -- wrong
```

## CI/CD

Ten GitHub Actions workflows (plus `.github/dependabot.yml`):

| Workflow | Trigger | Purpose |
|----------|---------|---------|
| `ci.yml` | push/PR to main | Rust tests, clippy, fmt, docs, MSRV, Python tests, wheel builds |
| `release-plz.yml` | push to main | Opens the release PR; after it merges, publishes to crates.io and creates tags |
| `release.yml` | `jpx-v*` tag | cargo-dist: binaries, GitHub Release, Homebrew, Docker |
| `python-release.yml` | `py-v*` tag | maturin wheels for all platforms, publish to PyPI via OIDC |
| `docker-mcp.yml` | `jpx-mcp-v*` tag, manual | Multi-arch jpx-mcp Docker images on GHCR |
| `docs.yml` | push/PR touching docs | mdbook build, link check, and mdbook-lint; deploys to GitHub Pages from main |
| `audit.yml` | push/PR touching Cargo manifests | cargo-audit security scan |
| `benchmarks.yml` | weekly cron Mon 06:00 UTC, manual | Criterion baseline history on main |
| `differential.yml` | weekly cron Mon 07:00 UTC, manual | jpx-core vs `jmespath` crate differential campaign (dated seed on schedule) |
| `json-workflows.yml` | PR/push touching workflow fixtures or crates | JSON workflow evaluation corpus |

### Release flow

1. A push to main runs release-plz, which opens or updates one release PR with version bumps and changelogs for all four Rust crates
2. The maintainer merges the release PR
3. release-plz publishes the crates to crates.io and creates the tags `jpx-core-v*`, `jpx-engine-v*`, `jpx-mcp-v*`, and `jpx-v*`, with GitHub releases for all but `jpx`
4. `jpx-v*` triggers cargo-dist (binaries, the `jpx` GitHub release, Homebrew); `jpx-mcp-v*` triggers the GHCR images
5. Python releases are separate: push a `py-v*` tag

A `feat!` or `fix!` title (or `BREAKING CHANGE`) bumps the minor version while below 1.0; check the release PR's version before merging it.

## JMESPath syntax guide

This section covers the most common syntax mistakes AI agents make when writing JMESPath expressions for jpx.

### Literal values use backtick-quoted JSON

Literals are backtick-delimited and must contain valid JSON inside:

```
`42`          -- number
`"hello"`     -- string (NOT `hello`, which is invalid JSON)
`true`        -- boolean
`null`        -- null
`[1, 2, 3]`  -- array
```

The most common mistake is writing `` `hello` `` instead of `` `"hello"` `` for string literals.

### Single-quoted strings are raw strings

Single quotes produce raw strings, mainly used as function arguments:

```
upper('hello')                     -- raw string arg
split(place, ', ')                 -- delimiter arg
format_date(ts, '%Y-%m-%d')       -- format string arg
```

### Filter comparisons use backtick literals

```
items[?price > `10`]               -- number comparison
items[?status == `"active"`]       -- string comparison (backtick + JSON string)
items[?enabled == `true`]          -- boolean comparison
```

### Expref (&) arguments

Functions that key on a field use expression references, matching the JMESPath spec:

```
sort_by(arr, &name)       -- expref (standard JMESPath)
group_by(arr, &name)      -- expref (preferred)
group_by(arr, 'name')     -- string key (legacy, still works)
```

Check function signatures with `jpx --describe <function>` or the MCP `describe` tool.

### Let expressions (JEP-18)

```
let $x = expr1, $y = expr2 in body
```

When projecting over a let-bound variable, use flatten `[]` not wildcard `[*]`:

```
let $items = data[*].name in sort($items[])     -- correct
let $items = data[*].name in sort($items[*])    -- fails
```

### Epoch timestamp conversion

USGS and many APIs use millisecond epoch timestamps. jpx datetime functions expect seconds:

```
format_date(divide(properties.time, `1000`), '%b %d %H:%M')
from_epoch(divide(timestamp, `1000`))
```

`format_date(epoch_seconds, format_string)` formats directly; there is no need to call `from_epoch` first.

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

- `search`: find functions by keyword
- `describe`: get function signature, description, and example
- `functions`: list functions, optionally filtered by category
- `categories`: list all 33 categories
- `similar`: find functions related to a given function

Always use `describe` to check a function's exact signature before using it.

## MCP server tools

The MCP server exposes 23 tools for hosts without a shell. Where a shell is available, use the jpx CLI so the document does not pass through the conversation. Key patterns:

- **`evaluate`** / **`evaluate_file`**: run a JMESPath expression against JSON text or a file
- **`batch_evaluate`**: run multiple expressions against the same JSON text
- **`evaluate_json`** (`input`, `expression`) / **`batch_evaluate_json`** (`input`, `expressions`): evaluate against a native JSON value (see below)
- **`validate`**: check expression syntax without executing
- **`explain`**: break down an expression into steps
- **`stats`** / **`paths`** / **`keys`** / **`inspect`**: analyze JSON structure before querying; `inspect` bounds traversal and output
- **`diff`** / **`patch`** / **`merge`**: JSON Patch (RFC 6902) and Merge Patch (RFC 7396)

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

The CLI supports multiple output formats: useful for demos and data export:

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
