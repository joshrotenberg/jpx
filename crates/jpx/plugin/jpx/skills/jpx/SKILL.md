---
name: jpx
description: Query, filter, count, and reshape JSON with the jpx CLI (JMESPath plus extension functions). Use for JSON from a command (gh --json, kubectl -o json, curl, cloud CLIs), an API response, a .json or NDJSON file, or whenever only part of a JSON document is needed.
---

# jpx

jpx evaluates JMESPath expressions against JSON. Reach for it whenever JSON
needs to be sliced before it is read, so only the fields that matter enter
the conversation.

Use it for:

- JSON printed by a command: `gh ... --json`, `kubectl -o json`, `curl`,
  `aws`, `docker inspect`. Pipe it in: `cmd | jpx 'expr'`.
- JSON or NDJSON files, one or many.
- One-off filters, projections, counts, sorts, and group-bys.
- Large documents: save the output once with `h=$(cmd | jpx --cache)`, read
  its shape with `jpx --from "$h" --schema`, then query only the fields
  needed with `jpx --from "$h" 'expr'`. `jpx --skills large-documents` has
  the workflow.

Do not use it to edit JSON files in place, or to carry state across many
steps; write a script for that.

## Start here

The binary carries its own instructions, matched to the installed version
and tested in its CI. Read the index once per session before writing
non-trivial expressions:

- `jpx --skills`: conventions and the topic list.
- `jpx --skills pipelines`: commands, files, NDJSON, shell loops.
- `jpx --skills debugging-queries`: a query returns `[]` or nothing.
- `jpx --skills search <words>`: find the topic for a task.
- `jpx --search <words>` and `jpx --describe <function>`: find extension
  functions by name, keyword, or task (`jpx --search "remove duplicates"`).

## Essentials

Project the fields you need:

```sh
printf '%s\n' '[{"number":1,"title":"Fix","author":{"login":"ada"}},{"number":2,"title":"Docs","author":{"login":"lin"}}]' > prs.json
jpx -c '[].{n: number, who: author.login}' -f prs.json
```

```text
[{"n":1,"who":"ada"},{"n":2,"who":"lin"}]
```

Print one unquoted line per string:

```sh
jpx -l -r '[].author.login' -f prs.json
```

```text
ada
lin
```

Filter and count. Literals are backtick JSON, so a string is
`` `"active"` `` and a bare word is a field name:

```sh
printf '%s\n' '{"items":[{"status":"active"},{"status":"done"},{"status":"active"}]}' > data.json
jpx -f data.json 'length(items[?status == `"active"`])'
```

```text
2
```

Single-quote the whole expression. Pass shell values with
`--arg name value` (string) or `--argjson name json` instead of
interpolating them into the expression:

```sh
jpx --arg who lin -c '[?author.login == $who].number' -f prs.json
```

```text
[2]
```
