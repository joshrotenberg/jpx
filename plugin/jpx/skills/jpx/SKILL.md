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
  `aws`, `docker inspect`.
- JSON or NDJSON files, one or many.
- One-off filters, projections, counts, sorts, and group-bys.
- Large documents: look at the shape first (`jpx --paths -f big.json`,
  `jpx --stats -f big.json`), then query only the fields needed.

Do not use it to edit JSON files in place, or to carry state across many
steps; write a script for that.

## Start here

The binary carries its own instructions, matched to the installed version
and tested in its CI:

```sh
jpx --skills              # index: conventions and topic list
jpx --skills pipelines    # commands, files, NDJSON, shell loops
```

Read the index once per session before writing non-trivial expressions.

## Essentials

```sh
gh pr list --json number,title,author | jpx '[].{n: number, who: author.login}'
jpx -f data.json 'items[?status == `"active"`] | length(@)'
jpx -l -r '[].name' -f users.json      # one unquoted line per string
```

Single-quote the whole expression. Literals are backtick JSON
(`` `true` ``, `` `"active"` ``, `` `30` ``); a bare word is a field name.
Use `--arg name value` or `--argjson name json` to pass shell values in
instead of interpolating them into the expression.

Find extension functions with `jpx --search <keyword>` and
`jpx --describe <function>`.
