# MCP Examples

This page demonstrates common workflows using the jpx MCP server with Claude or other AI assistants.

## Typed Tool Composition

An application can pass structured data between tools directly, without having
a model transcribe a payload or using JSON strings or temporary payload files.
This Rust excerpt uses the fixture source tool in the executable regression
`source_tool_to_typed_evaluation_to_consumer_and_wire_size` in
`crates/jpx-mcp/tests/typed_composition.rs`:

```rust
let source = client.call_tool("fixture_source", serde_json::json!({})).await;
assert!(!source.is_error);
let mut args = serde_json::json!({
    "expression": "records[?active].{id: id, label: label}"
});
args["input"] = source.structured_content.unwrap();
let response = client.call_tool("evaluate_json", args).await;
assert!(!response.is_error);
let rows = &response.structured_content.as_ref().unwrap()["result"];
assert_eq!(rows[0]["id"].as_u64(), Some(9_007_199_254_740_993));
```

Run the example and its byte measurement with:

```bash
cargo test --offline --locked -p jpx-mcp --test typed_composition \
  source_tool_to_typed_evaluation_to_consumer_and_wire_size -- --nocapture
```

The test measures the full serialized `CallToolResult`, including text content
and `structuredContent`. JSON-RPC framing adds another 34 bytes for the example
response with numeric request ID `1`; other IDs and transports can add different
overhead. The 50 MiB input ceiling does not bound this response size or evaluation
allocations. See [typed limits and precision](./tools.md#typed-limits-and-precision).

## Data Exploration

### Understanding Unknown JSON

When you receive unfamiliar JSON data, start by exploring its structure:

```text
User: I have this API response, can you help me understand it?

Claude: Let me analyze the structure first.

[Uses stats tool]
{
  "input": "{\"users\": [{\"id\": 1, \"profile\": {\"name\": \"Alice\", \"settings\": {\"theme\": \"dark\"}}}]}"
}

Result:
{
  "root_type": "object",
  "size_bytes": 83,
  "size_human": "83 bytes",
  "depth": 5,
  "key_count": 1
}

[Uses paths tool]
{
  "input": "{\"users\": [{\"id\": 1, \"profile\": {\"name\": \"Alice\"}}]}",
  "include_types": true
}

Result:
[
  {
    "path": "@",
    "path_type": "object"
  },
  {
    "path": "users",
    "path_type": "array"
  },
  {
    "path": "users.0",
    "path_type": "object"
  },
  {
    "path": "users.0.id",
    "path_type": "number"
  },
  {
    "path": "users.0.profile",
    "path_type": "object"
  },
  {
    "path": "users.0.profile.name",
    "path_type": "string"
  }
]
```

### Finding the Right Function

When you need to transform data but aren't sure which function to use:

```text
User: I need to remove duplicate entries from an array

Claude: Let me search for relevant functions.

[Uses search tool]
{
  "query": "remove duplicates array unique"
}

Claude: The first three hits are dedupe, union, unique_by_expr. Use unique to remove duplicates throughout the array. Use dedupe to collapse adjacent duplicates.

[Uses describe tool]
{
  "name": "unique"
}

Result:
{
  "name": "unique",
  "category": "Array",
  "description": "Remove duplicate values",
  "signature": "array -> array",
  "example": "unique([1, 2, 1, 3]) -> [1, 2, 3]",
  "is_standard": false
}
```

## Query Building

### Iterative Query Development

Build complex queries step by step:

```text
User: Help me extract active premium users with their subscription dates

Claude: Let me build this query incrementally.

[Uses evaluate tool - Step 1: Filter active users]
{
  "input": "{\"users\": [{\"name\": \"Alice\", \"status\": \"active\", \"plan\": \"premium\", \"since\": \"2024-01-15\"}, {\"name\": \"Bob\", \"status\": \"inactive\", \"plan\": \"free\", \"since\": \"2023-06-01\"}]}",
  "expression": "users[?status == `\"active\"`]"
}

[Uses evaluate tool - Step 2: Add premium filter]
{
  "input": "{\"users\": [{\"name\": \"Alice\", \"status\": \"active\", \"plan\": \"premium\", \"since\": \"2024-01-15\"}, {\"name\": \"Bob\", \"status\": \"inactive\", \"plan\": \"free\", \"since\": \"2023-06-01\"}]}",
  "expression": "users[?status == `\"active\"` && plan == `\"premium\"`]"
}

[Uses evaluate tool - Step 3: Project fields]
{
  "input": "{\"users\": [{\"name\": \"Alice\", \"status\": \"active\", \"plan\": \"premium\", \"since\": \"2024-01-15\"}, {\"name\": \"Bob\", \"status\": \"inactive\", \"plan\": \"free\", \"since\": \"2023-06-01\"}]}",
  "expression": "users[?status == `\"active\"` && plan == `\"premium\"`].{name: name, member_since: since}"
}

Result:
[
  {
    "name": "Alice",
    "member_since": "2024-01-15"
  }
]
```

### Validating Expressions

Check syntax before running on large datasets:

```text
[Uses validate tool]
{
  "expression": "users[?active].name | sort(@"
}

Result:
{
  "valid": false,
  "error": "Parse error: Unexpected nud token -- found Eof\nusers[?active].name | sort(@\n                            ^"
}

[Uses validate tool]
{
  "expression": "users[?active].name | sort(@)"
}

Result:
{
  "valid": true
}
```

## Batch Operations

### Multiple Extractions

Extract several pieces of information at once:

```text
[Uses batch_evaluate tool]
{
  "input": "{\"items\": [1, 2, 3, 4, 5], \"metadata\": {\"count\": 5, \"type\": \"numbers\"}}",
  "expressions": [
    "length(items)",
    "sum(items)",
    "avg(items)",
    "metadata.type"
  ]
}

Result:
  length(items): 5
  sum(items): 15
  avg(items): 3
  metadata.type: "numbers"
```

## File Operations

### Working with Large Files

Query files directly without sending their contents through the MCP protocol:

Start `jpx-mcp` with `--allow-root /path/to` when using HTTP. Stdio keeps its
historical unrestricted behavior unless one or more allowed roots are supplied.

In default mode, ISO dates in `YYYY-MM-DD` format sort chronologically as strings. For this example, save the following JSON in `/path/to/large-dataset.json`.

```json
{"records":[{"timestamp":"2024-01-01"},{"timestamp":"2024-01-02"}]}
```

```text
[Uses evaluate_file tool]
{
  "file_path": "/path/to/large-dataset.json",
  "expression": "records[?timestamp > `\"2024-01-01\"`] | length(@)"
}

Result: 1
```

## JSON Transformations

### Generating Patches

Track changes between document versions:

```text
[Uses diff tool]
{
  "source": "{\"version\": 1, \"config\": {\"debug\": true, \"timeout\": 30}}",
  "target": "{\"version\": 2, \"config\": {\"debug\": false, \"timeout\": 60, \"retries\": 3}}"
}

Result:
[
  {"op": "replace", "path": "/version", "value": 2},
  {"op": "replace", "path": "/config/debug", "value": false},
  {"op": "replace", "path": "/config/timeout", "value": 60},
  {"op": "add", "path": "/config/retries", "value": 3}
]
```

### Applying Updates

Merge configuration updates:

```text
[Uses merge tool]
{
  "input": "{\"database\": {\"host\": \"localhost\", \"port\": 5432}, \"cache\": {\"enabled\": true}}",
  "patch": "{\"database\": {\"host\": \"db.example.com\"}, \"cache\": null}"
}

Result:
{
  "database": {"host": "db.example.com", "port": 5432}
}
```

Note: Setting a key to `null` in merge patch removes it.

## Function Discovery Workflows

### Learning New Functions

Explore related functionality:

```text
[Uses similar tool]
{
  "function": "snake_case"
}

Claude: The same_category matches include abbreviate, camel_case, capitalize. The similar_signature matches include abs, abs_fn, acos.
```

### Category Exploration

See all functions in a category:

```text
[Uses functions tool]
{
  "category": "datetime"
}

Claude: The datetime category includes from_epoch, which converts Unix seconds to an ISO 8601 string, and format_date, which formats Unix seconds with the supplied format string.
```
