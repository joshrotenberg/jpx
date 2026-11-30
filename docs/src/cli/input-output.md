# Input and Output

How jpx reads JSON, writes results, and handles several inputs, query files,
and patches.

## Reading Input

jpx can read JSON from multiple sources:

### Standard Input (stdin)

```bash
echo '{"name": "Alice"}' | jpx 'name'
# "Alice"

cat data.json | jpx 'users[*].name'
curl -s https://api.example.com/data | jpx 'results[0]'
```

### File Input

```bash
# Trailing argument (jq-style)
jpx 'users[*].name' data.json

# Explicit input and expression flags
jpx -e 'users[*].name' -f data.json
jpx --file users.json 'length(@)'
```

With `jpx EXPR FILE`, an existing trailing file supplies the input. When using `-e`, pass the input explicitly with `-f`.

See [Processing Multiple Files](#processing-multiple-files) to evaluate several files in one run.

### Null Input

Use `-n` or `--null-input` for expressions that don't need input data:

```bash
jpx -n 'now()'
# Unix timestamp in seconds (varies with the current time)

jpx -n 'uuid()'
# "550e8400-e29b-41d4-a716-446655440000"

jpx -cn 'range(`1`, `5`)'
# [1,2,3,4]
```

## Writing Output

### Pretty Printing (default)

By default, jpx pretty-prints JSON output with colors:

```bash
echo '{"a":1,"b":2}' | jpx '@'
```

Output:

```json
{
  "a": 1,
  "b": 2
}
```

### Compact Output

Use `-c` for single-line output:

```bash
echo '{"a":1,"b":2}' | jpx -c '@'
```

Output:

```json
{"a":1,"b":2}
```

### Raw Strings

Use `-r` to output strings without quotes:

```bash
echo '{"msg": "hello"}' | jpx -r 'msg'
```

Output:

```text
hello
```

### Output to File

Write results to a file:

```bash
jpx 'users[*].email' -f data.json -o emails.json
# (writes to emails.json)
```

## Slurp Mode

Read multiple JSON objects into an array:

```bash
echo '{"a":1}
{"b":2}
{"c":3}' | jpx -s 'length(@)'
```

Output:

```json
3
```

## Processing Multiple Files

### Evaluate Once Per File

Use `--per-file` to reuse one jpx process across a corpus. The shell expands
globs; jpx evaluates the expression independently for every resulting path:

```bash
jpx --per-file --lines 'metadata.title' *.json

# Repeated -f/--file is equivalent
jpx --per-file --lines -f first.json -f second.json 'metadata.title'
```

Per-file results form one outer array. `--lines` writes exactly one JSON value
per input file; without it, the outer array is rendered normally.

The `$file` binding contains the path exactly as passed, which makes provenance
easy to include in each result:

```bash
jpx --per-file --lines '{file: $file, title: metadata.title}' *.json
```

Combine `--per-file` with `--slurp` for JSONL files. Each file is slurped
separately before evaluation:

```bash
jpx --per-file --slurp --lines \
  -Q sessions.jpx:session-row ~/.local/share/sessions/*.jsonl
```

`--per-file` conflicts with `--stream` and `--null-input`. The `$file` binding
is a jpx extension and is unavailable in `--strict` mode.

### Shell Loop Alternative

For workflows needing custom per-file control, a shell loop remains useful:

```bash
for f in *.json; do
  jpx -f "$f" 'metadata.title'
done
```

### Combining Files with Slurp

Use `-s` or `--slurp` to combine multiple JSON values into an array:

```bash
cat file1.json file2.json file3.json | jpx -s 'length(@)'
# 3

cat *.json | jpx -s '[*].name'
```

### Streaming JSON Lines (NDJSON)

Use `--stream` (or `--each`) for newline-delimited JSON:

```bash
# Process each line independently
cat events.ndjson | jpx --stream 'event_type'

# Filter and transform streaming data. Each line is an object, so use if()
# rather than an array filter; null results are skipped
cat logs.ndjson | jpx --stream "if(level == 'error', message, \`null\`)"
```

Streaming mode uses constant memory regardless of file size. For aggregates
across all records (counts, `group_by`, sorting), use `--slurp` instead;
`--stream` and `--slurp` conflict.

Tested recipes live in
[`crates/jpx/tests/fixtures/agent_recipes/recipes.json`](https://github.com/joshrotenberg/jpx/blob/main/crates/jpx/tests/fixtures/agent_recipes/recipes.json).

## Expression as Positional Argument

The expression can be the first positional argument, with an optional trailing file:

```bash
jpx 'users[*].name' data.json
jpx 'users[*].name' -f data.json
```

Or use `-e` / `--expression`:

```bash
jpx -e 'users[*].name' -f data.json
```

## Chaining Expressions

Three ways to chain transformations:

```bash
# 1. Pipes within a single expression (most common)
jpx 'users | [*].name | sort(@)' -f data.json

# 2. Multiple positional arguments
jpx 'users' '[*].name' 'sort(@)' -f data.json

# 3. Multiple -e flags
jpx -e 'users' -e '[*].name' -e 'sort(@)' -f data.json
```

All three are equivalent - each expression receives the output of the previous one.

## Query Files

Store queries in files for reuse:

### Plain Text Query Files

```bash
# query.txt contains: users[?active].{name: name, email: email}
jpx -Q query.txt -f data.json
```

### Query Libraries (.jpx)

Create reusable query collections:

```sql
-- queries.jpx
-- :name active-users
-- :desc Get all active users
users[?active]

-- :name user-emails
-- :desc Extract just the email addresses
users[*].email
```

Run named queries:

```bash
jpx -Q queries.jpx:active-users -f data.json

# Or with --query flag
jpx -Q queries.jpx --query user-emails -f data.json

# List available queries
jpx -Q queries.jpx --list-queries
```

See [Query Files](./query-files.md) for more details.

## JSON Patch Operations

### Generate Patches

Compare two files and generate a JSON Patch (RFC 6902):

```bash
jpx --diff original.json modified.json > changes.patch
```

### Apply Patches

Apply a patch to a document:

```bash
jpx --patch changes.patch -f document.json > updated.json
```

### Merge Patches

Apply a JSON Merge Patch (RFC 7396):

```bash
jpx --merge updates.json -f document.json
```

## Verbose Mode

See expression details and timing:

```bash
echo '{"x": 1}' | jpx -v 'x'
```

Output:

```text
Input: object (1 keys)

[1] Expression: x
[1] Result: number (1)
[1] Time: 0.040ms

Total time: 0.214ms
1
```

## Quiet Mode

Quiet mode suppresses warnings about skipped streaming records. Fatal errors still go to stderr.

```bash
printf '%s\n' '1' 'bad' '2' | jpx -q --stream '@'
# 1
# 2
```

## Color Control

Control colorized output:

```bash
jpx --color=always 'name' -f data.json  # Force colors
jpx --color=never 'name' -f data.json   # No colors
jpx --color=auto 'name' -f data.json    # Auto-detect (default)
```

## Tips

### Checking File Validity

Use `--stats` to quickly validate and analyze a JSON file:

```bash
jpx --stats -f data.json
```

### Exploring File Structure

Use `--paths` to see all paths in a JSON document:

```bash
jpx --paths -f data.json

# With types
jpx --paths --types -f data.json

# With values
jpx --paths --values -f data.json
```

Use `--schema` to inspect field types across array elements. Cache a document to inspect it and run further queries by handle.

```bash
jpx --schema -f data.json
handle=$(jpx --cache -f data.json)
jpx --from "$handle" --schema
jpx --from "$handle" 'users[*].name'
```

See the [CLI reference](./commands.md#data-analysis) for cache listing and cleanup.

### Benchmarking File Operations

Measure query performance on a file:

```bash
jpx --bench 1000 -f large-data.json 'complex[*].transformation'
```
