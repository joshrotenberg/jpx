# Strict Mode

Ordinary strict evaluation limits queries to the 26 standard JMESPath functions and rejects [let expressions](./syntax.md#let-expressions-jep-18). In 0.7.0, the CLI streaming path accepts `let` under `--stream --strict`.

The [compatibility audit](../appendix/compatibility-audit.md) records limited original and
Community specification probes against current default/strict behavior. Strict
mode shares the parser with default mode; function restrictions and let policy
alone do not establish complete grammar or specification conformance.

## Enabling Strict Mode

Use the `--strict` flag or set the `JPX_STRICT=1` environment variable:

```bash
# Via flag
echo '{"name": "alice"}' | jpx --strict 'upper(name)'
# Error: Unknown function: upper

# Via environment variable
export JPX_STRICT=1
echo '{"items": [1, 2, 3]}' | jpx 'length(items)'
# 3
```

## Standard JMESPath Functions

In strict mode, only these functions are available:

| Function | Description |
|----------|-------------|
| `abs(n)` | Absolute value |
| `avg(array)` | Average of numbers |
| `ceil(n)` | Round up |
| `contains(subject, search)` | Check if contains value |
| `ends_with(str, suffix)` | Check string suffix |
| `floor(n)` | Round down |
| `join(glue, array)` | Join strings |
| `keys(obj)` | Object keys |
| `length(subject)` | Length of array/string/object |
| `map(&expr, array)` | Transform each element |
| `max(array)` | Maximum value |
| `max_by(array, &expr)` | Maximum by expression |
| `merge(obj1, obj2, ...)` | Merge objects |
| `min(array)` | Minimum value |
| `min_by(array, &expr)` | Minimum by expression |
| `not_null(arg1, arg2, ...)` | First non-null value |
| `reverse(array)` | Reverse array |
| `sort(array)` | Sort array |
| `sort_by(array, &expr)` | Sort by expression |
| `starts_with(str, prefix)` | Check string prefix |
| `sum(array)` | Sum of numbers |
| `to_array(arg)` | Convert to array |
| `to_number(arg)` | Convert to number |
| `to_string(arg)` | Convert to string |
| `type(arg)` | Get type name |
| `values(obj)` | Object values |

## Use Cases

### Portable Queries

For queries you plan to use across implementations, exercise their standard functions in strict mode.

```bash
# Test your query works with standard JMESPath
jpx --strict '[?status == `"active"`].name | sort(@)' -f users.json
```

### CI/CD Validation

Use `--check` to validate library syntax. To catch extension calls, also execute each named query under `--strict` with a fixture that reaches its function calls.

```bash
jpx -Q queries.jpx --check
jpx --strict -Q queries.jpx:active-users -f data.json
```

### Gradual Migration

When migrating from another JMESPath tool, start in strict mode and gradually adopt extensions as needed.

## Checking if an Expression Uses Extensions

Use `--explain` to see what functions an expression uses:

```bash
jpx --explain 'users[*].name | unique(@) | sort(@)'
```

The `unique` function is an extension, while `sort` is standard.

## MCP Server Strict Mode

The MCP server also supports strict mode. When configured with `--strict`, only standard JMESPath functions are available:

```json
{
  "mcpServers": {
    "jpx-strict": {
      "command": "jpx-mcp",
      "args": ["--strict"]
    }
  }
}
```
