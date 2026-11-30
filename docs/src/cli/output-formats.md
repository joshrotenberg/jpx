# Output Formats

jpx supports multiple output formats beyond JSON, making it easy to integrate with other tools and workflows.

## Available Formats

| Flag | Short | Description |
|------|-------|-------------|
| `--yaml` | `-y` | YAML format |
| `--toml` | | TOML format |
| `--csv` | | Comma-separated values |
| `--tsv` | | Tab-separated values |
| `--lines` | `-l` | One JSON value per line (JSONL) |
| `--table` | `-t` | Formatted table (for arrays of objects) |
| `--parquet` | | Parquet file (requires `-o`) |

## YAML Output

YAML is great for human-readable configuration files and nested data structures.

```bash
# Simple object
echo '{"name": "alice", "age": 30}' | jpx '@' --yaml
```

```yaml
age: 30
name: alice
```

```bash
# Nested structures
echo '{"server": {"host": "localhost", "port": 8080}}' | jpx '@' -y
```

```yaml
server:
  host: localhost
  port: 8080
```

```bash
# Arrays
echo '[{"name": "alice"}, {"name": "bob"}]' | jpx '@' --yaml
```

```yaml
- name: alice
- name: bob
```

YAML output preserves JSON value types, including strings that resemble booleans
or numbers. Quoting and layout may change between releases; compare parsed values
rather than YAML bytes. Output ends with a newline, with additional trailing
newlines retained when they are part of a multiline string.

### YAML Use Cases

- Converting JSON configs to YAML for Kubernetes, Docker Compose, etc.
- Human-readable output for debugging
- Generating configuration files

```bash
# Extract and convert to YAML
jpx '[*].{name: name, role: role}' -f users.json --yaml > users.yaml
```

## TOML Output

TOML is ideal for configuration files, especially in the Rust ecosystem.

```bash
# Simple object
echo '{"name": "myapp", "version": "1.0.0"}' | jpx '@' --toml
```

```toml
name = "myapp"
version = "1.0.0"
```

```bash
# Nested tables
echo '{"database": {"host": "localhost", "port": 5432}}' | jpx '@' --toml
```

```toml
[database]
host = "localhost"
port = 5432
```

### TOML Use Cases

- Generating Cargo.toml snippets
- Creating configuration files for Rust applications
- Converting JSON API responses to TOML configs

## CSV Output

CSV format is perfect for tabular data that needs to go into spreadsheets or databases.

```bash
# Array of objects becomes a table
echo '[{"name": "alice", "age": 30}, {"name": "bob", "age": 25}]' | jpx '@' --csv
```

```csv
age,name
30,alice
25,bob
```

Use `--columns` to select and order fields explicitly. Missing fields become
empty cells, unlisted fields are omitted, and dotted names select flattened
nested fields:

```bash
jpx --csv --columns name,address.city,age '@' users.json
jpx --table --columns when,title,msgs,tools '@' sessions.json
```

Without `--columns`, table, CSV, and TSV headers remain alphabetical for stable
backward-compatible output. Explicit column order takes precedence over
`-S/--sort-keys` and also works with streaming CSV/TSV.

### Nested Object Flattening

Nested objects are automatically flattened using dot notation:

```bash
echo '[
  {"name": "alice", "address": {"city": "NYC", "zip": "10001"}},
  {"name": "bob", "address": {"city": "LA", "zip": "90001"}}
]' | jpx '@' --csv
```

```csv
address.city,address.zip,name
NYC,10001,alice
LA,90001,bob
```

### Arrays in Cells

Arrays are JSON-encoded within cells:

```bash
echo '[{"name": "alice", "tags": ["admin", "dev"]}]' | jpx '@' --csv
```

```csv
name,tags
alice,"[""admin"",""dev""]"
```

### Single Objects

A single object is output as a single-row table:

```bash
echo '{"name": "alice", "role": "admin"}' | jpx '@' --csv
```

```csv
name,role
alice,admin
```

### Array of Primitives

Arrays of primitives become single-column output (no header):

```bash
echo '[1, 2, 3, 4, 5]' | jpx '@' --csv
```

```csv
1
2
3
4
5
```

### CSV Use Cases

- Exporting data for Excel or Google Sheets
- Loading into databases
- Generating reports

```bash
# Export user emails for a mailing list
jpx '[*].{email: email, name: name}' -f users.json --csv > contacts.csv
```

## TSV Output

TSV (tab-separated values) works the same as CSV but uses tabs instead of commas. This is useful for:

- Unix command-line tools that expect tab-separated input
- Pasting directly into spreadsheets
- Avoiding issues with commas in data

```bash
echo '[{"name": "alice", "city": "New York"}, {"name": "bob", "city": "Los Angeles"}]' | jpx '@' --tsv
```

```text
city	name
New York	alice
Los Angeles	bob
```

### TSV Use Cases

```bash
# Pipe to awk for further processing
jpx '[*].{name: name, score: score}' -f data.json --tsv | awk -F'\t' '$2 > 90'

# Pipe to column for pretty printing
jpx '@' -f users.json --tsv | column -t -s $'\t'
```

## Lines Output (JSONL)

The `--lines` flag outputs one JSON value per line, also known as JSON Lines (JSONL) or newline-delimited JSON (NDJSON).

```bash
echo '[1, 2, 3, "hello", {"key": "value"}]' | jpx '@' --lines
```

```text
1
2
3
"hello"
{"key":"value"}
```

```bash
# Array of objects
echo '[{"id": 1}, {"id": 2}, {"id": 3}]' | jpx '@' -l
```

```json
{"id":1}
{"id":2}
{"id":3}
```

### Lines Use Cases

- Streaming processing with tools like `jq`, `grep`, or `awk`
- Log file format
- Parallel processing (each line is independent)
- Piping to other JSON tools

```bash
# Process each line with another tool
jpx '[*]' -f events.json --lines | while read -r line; do
  echo "$line" | jpx 'timestamp'
done

# Filter with grep
jpx '@' -f logs.json --lines | grep '"level":"error"'

# Count items
jpx '[*]' -f data.json --lines | wc -l
```

## Table Output

The `--table` flag renders arrays of objects as formatted tables, perfect for terminal display.

```bash
echo '[{"name": "alice", "age": 30}, {"name": "bob", "age": 25}]' | jpx '@' --table
```

```text
╭─────┬───────╮
│ age │ name  │
├─────┼───────┤
│ 30  │ alice │
│ 25  │ bob   │
╰─────┴───────╯
```

### Table Styles

Use `--table-style` to choose different table formats:

| Style | Description |
|-------|-------------|
| `unicode` | Default, uses box-drawing characters |
| `ascii` | ASCII characters only (`+`, `-`, `|`) |
| `markdown` | GitHub-flavored markdown tables |
| `plain` | No borders, space-separated |
| `rounded` | Rounded Unicode corners |
| `sharp` | Sharp Unicode corners |
| `modern` | Modern Unicode style |

```bash
# ASCII style (for older terminals)
echo '[{"name": "alice", "age": 30}]' | jpx '@' -t --table-style ascii
```

```text
+-----+-------+
| age | name  |
+-----+-------+
| 30  | alice |
+-----+-------+
```

```bash
# Markdown style (for documentation)
echo '[{"name": "alice", "age": 30}, {"name": "bob", "age": 25}]' | jpx '@' -t --table-style markdown
```

```text
| age | name  |
|-----|-------|
| 30  | alice |
| 25  | bob   |
```

### Table Use Cases

- Quick data inspection in the terminal
- Generating markdown tables for documentation
- Human-readable output for reports

```bash
# Display users as a table
jpx '[*].{name: name, email: email, role: role}' -f users.json --table

# Generate markdown documentation
jpx '[*].{Function: name, Description: description}' -f functions.json -t --table-style markdown > docs/functions.md
```

## Parquet Output

Parquet input and output require the `parquet` Cargo feature. To enable it, install with `cargo install jpx --features parquet`. Check for `--parquet` in `jpx --help` to see whether your build supports it.

The `--parquet` flag writes query results as a Parquet file using Snappy compression. This requires `--output` (`-o`) to specify the output path.

```bash
# Convert JSON to Parquet for analytics
jpx '@' -f events.json --parquet -o events.parquet
```

Parquet works best with arrays of objects (tabular data). It is ideal for:

- Large dataset export for analytics tools (DuckDB, Polaris, Spark)
- Columnar storage with built-in compression
- Interop with data science workflows

| Flag | Description |
|------|-------------|
| `--parquet` | Output as Parquet file (requires `-o`) |

Parquet input is also supported -- jpx auto-detects `.parquet` and `.pq` file extensions:

```bash
# Query a Parquet file directly
jpx 'length(@)' -f data.parquet
```

Reading Parquet emits every schema field as a JSON key, including fields whose
value is `null`. This also applies to fields inside non-null nested objects;
a null object or list remains `null`, and null list elements are preserved.
Arrow/Parquet cannot distinguish an originally missing JSON field from an
explicit null in that schema column, so a missing field is emitted as `null`
when read back. Queries such as `keys(@)` and `length(@)` therefore include
nullable schema fields.

JSON-to-Parquet export accepts null elements inside lists of objects or lists,
including when null-only rows precede the first non-null element. Null elements
provide no type evidence during inference; the original values and positions
are preserved in the stored data. A list with only null or empty observations
has Arrow's null element type until non-null evidence is available.

## Combining with Expressions

Output formats work with any JMESPath expression:

```bash
# Extract specific fields and output as YAML
echo '[{"name": "alice", "age": 30, "email": "alice@example.com"}]' | \
  jpx '[*].{name: name, email: email}' --yaml
```

```yaml
- email: alice@example.com
  name: alice
```

```bash
# Filter and export as CSV
jpx '[?status == `"active"`].{id: id, name: name}' -f users.json --csv
```

```bash
# Aggregate and output as TOML
jpx '{total: length(@), active: length([?active])}' -f users.json --toml
```

```toml
active = 42
total = 100
```

## Output to Files

Use `-o` for formatted output such as JSON, YAML, CSV, and TOML. Ordinary raw string (`-r`) and joined (`-j`) output goes to stdout. Use shell redirection to save it.

```bash
# Save as YAML
jpx '@' -f config.json --yaml -o config.yaml

# Save as CSV
jpx '[*].{name: name, email: email}' -f users.json --csv -o contacts.csv

# Save as TOML
jpx '@' -f settings.json --toml -o settings.toml
```

## Format Selection Tips

| Use Case | Recommended Format |
|----------|-------------------|
| Human-readable config | `--yaml` |
| Rust/Python config files | `--toml` |
| Spreadsheet export | `--csv` |
| Unix pipeline processing | `--tsv` or `--lines` |
| Streaming/logging | `--lines` |
| Database import | `--csv` |
| API debugging | `--yaml` |
| Terminal display | `--table` |
| Markdown documentation | `--table --table-style markdown` |
| Analytics / data science | `--parquet -o file.parquet` |
