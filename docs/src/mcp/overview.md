# MCP Server Overview

jpx can run as an [MCP (Model Context Protocol)](https://modelcontextprotocol.io/) server, allowing AI assistants like Claude to use JMESPath for JSON querying and transformation.

## What is MCP?

MCP is an open protocol that enables AI assistants to interact with external tools and data sources. By running jpx as an MCP server, you give Claude (and other MCP-compatible assistants) the ability to:

- Query JSON data using JMESPath expressions
- Transform and manipulate JSON structures
- Use all 470+ extension functions
- Explore available functions and their documentation

## MCP or the CLI?

Use the MCP server in hosts that have no shell, such as Claude Desktop chat or
claude.ai. There the JSON is already in the conversation, and the tools compute
exact answers (counts, filters, group-bys, diffs) instead of the model
estimating them.

Where the agent has a shell (Claude Code, Codex, most coding agents), use the
jpx CLI instead. `cmd | jpx 'expr'` keeps the document out of the conversation
entirely, while every MCP tool except `evaluate_file` needs the document in the
request, so the model reads it and then writes it out again. Install the
skills-only plugin with `jpx --plugin install`; see the
[CLI reference](../cli/commands.md).

## Why Use jpx with Claude?

When working with JSON data in Claude, jpx provides:

- **Precise queries**: Extract exactly the data you need
- **Complex transformations**: Reshape data structures on the fly
- **Powerful functions**: String manipulation, math, dates, hashing, and more
- **Consistent results**: Deterministic query execution

## Available Tools

The MCP server exposes **23 tools** organized by purpose:

### Query Execution

| Tool | Description |
|------|-------------|
| `evaluate` | Run a JMESPath expression against JSON text input |
| `evaluate_json` | Query a native JSON value; return a versioned structured result |
| `evaluate_file` | Query permitted JSON files directly from disk (disabled by default over HTTP) |
| `batch_evaluate` | Run multiple expressions against the same input |
| `batch_evaluate_json` | Query a native JSON value with ordered structured results and per-expression errors |
| `validate` | Check expression syntax without executing |
| `explain` | Break down an expression into steps with complexity rating |

For programmatic composition, pass a source tool's structured value as the
required `input` to `evaluate_json` or `batch_evaluate_json`. Strings stay literal;
explicit null is valid. These two tools advertise output schemas and return
`schema_version: 1` envelopes in both `structuredContent` and JSON text.
Input is limited to 50 MiB of compact serialized UTF-8 JSON, and batches to 1000
expressions. Transport allocation, evaluation allocation and output size are
not bounded by these checks. See [typed tool contracts](tools.md#evaluate_json)
and the [programmatic example](examples.md#typed-tool-composition).

### Function Discovery

| Tool | Description |
|------|-------------|
| `search` | Fuzzy search for functions by name, description, category, or signature |
| `similar` | Find functions related to a specified function |
| `suggest_function` | Describe a task in natural language and get ranked function suggestions |
| `functions` | List available functions (optionally filter by category) |
| `describe` | Get detailed info for a specific function |
| `batch_describe` | Get details for several functions in one call |
| `categories` | List all function categories |

### JSON Utilities

Tools for JSON manipulation (RFC 6902/7396):

| Tool | Description |
|------|-------------|
| `format` | Pretty-print JSON with configurable indentation |
| `diff` | Generate RFC 6902 JSON Patch between documents |
| `patch` | Apply RFC 6902 JSON Patch operations |
| `merge` | Apply RFC 7396 JSON Merge Patch |
| `keys` | Extract object keys (optionally recursive with dot notation) |
| `stats` | Analyze JSON structure (type, size, depth, field analysis) |
| `paths` | Extract all paths in dot notation (e.g., `users[0].name`) |
| `inspect` | Bounded JSON Pointer preview with depth, path, sample and byte limits |

### Server Info

| Tool | Description |
|------|-------------|
| `engine_info` | Get engine version, function count, strict mode, and filesystem policy |

## Typical Workflow for AI Agents

1. **Analyze data**: Use `stats` and `paths` to understand the JSON structure
2. **Discover functions**: Use `search` to find relevant functions, `similar` to explore alternatives
3. **Build query**: Use `validate` to check syntax, `explain` to understand complex expressions
4. **Execute**: Use `evaluate`/`batch_evaluate` for JSON text or `evaluate_json`/`batch_evaluate_json` for native JSON values
5. **Transform**: Use `diff`, `patch`, or `merge` for modifications

## Getting Started

See [Setup](./setup.md) to configure jpx as an MCP server for Claude Desktop.
