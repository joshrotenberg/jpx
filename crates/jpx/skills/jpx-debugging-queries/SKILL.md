---
name: jpx-debugging-queries
description: Find out why a jpx query returns [], prints nothing, or fails. Use when a filter matches nothing, a field comes back empty, an expression will not parse, or you need to see a document's real field names, types, or schema before writing a query.
---

# Debug jpx queries

Most broken queries do not fail: they return `[]` or print nothing, because
JMESPath turns a missing field into `null` and drops nulls from projections.
Check the document's real shape first, then the expression.

Run the examples in order in one scratch directory. Each `text` block shows
exactly what the example prints.

## See the real field names and types

`--schema` prints the document's JSON Schema, merged across every array
element: a field that only some elements have is missing from `required`, and
a field that is sometimes null has a type list. Add an expression to describe
part of the document. `-S` keeps the key order stable:

```sh
printf '%s\n' '[{"id":1,"user":"ada"},{"id":2,"user":null,"tags":["x"]}]' > events.json
jpx --schema -S -c -f events.json
```

```text
{"items":{"properties":{"id":{"type":"integer"},"tags":{"items":{"type":"string"},"type":"array"},"user":{"type":["null","string"]}},"required":["id","user"],"type":"object"},"type":"array"}
```

`--paths --distinct --types` lists every path once, with `[]` for any array
index, and the types seen there across all elements; `sort` keeps the order
stable:

```sh
cat > pods.json <<'JSON'
{"items":[{"name":"api-7f9","ns":"prod","status":"Running","restarts":0,"node":{"name":"n1","zone":"a"}},
 {"name":"worker-2c1","ns":"prod","status":"CrashLoopBackOff","restarts":14,"node":{"name":"n2","zone":"b"}},
 {"name":"web-9d0","ns":"dev","status":"Running","restarts":2,"node":{"name":"n1","zone":"a"}}]}
JSON
jpx --paths --distinct --types -f pods.json | sort
```

```text
.                  object
items              array
items[]            object
items[].name       string
items[].node       object
items[].node.name  string
items[].node.zone  string
items[].ns         string
items[].restarts   integer
items[].status     string
```

Without `--distinct`, `--paths` prints one line per array element, which is
too long to read for a large document.

For a large document, list one object's keys instead, or summarize an array of
objects with `--stats`, which reports each field's type and how often it is
null:

```sh
jpx -c 'sort(keys(items[0]))' -f pods.json
jpx 'items' -f pods.json | jpx --stats | grep -A1 '^  restarts$'
```

```text
["name","node","ns","restarts","status"]
  restarts
    Type: integer
```

## A missing field returns [] or nothing

Field names are case-sensitive. A projection over a misspelled field returns
`[]`, and a single missing field returns `null`, which prints nothing. Wrap the
expression in `type()` to see what it produced, or use `-x` to turn a null or
false result into exit status 1:

```sh
jpx -c 'items[].Name' -f pods.json
jpx 'type(items[0].Name)' -f pods.json
jpx -x 'items[0].Name' -f pods.json || echo "null or false"
```

```text
[]
"null"
null or false
```

## Filter arrays, not objects

`[?...]` only filters arrays. Applied to an object it returns `null`. Check
what the current node is with `type(@)`, then filter the array inside it:

```sh
jpx 'type(@)' -f pods.json
jpx -c 'items[?ns == `"prod"`].name' -f pods.json
```

```text
"object"
["api-7f9","worker-2c1"]
```

## Flatten nested arrays

`[*]` keeps one list per parent; `[]` flattens one level, which is usually
what a list of values needs:

```sh
printf '%s\n' '{"pods":[{"c":[{"image":"a"},{"image":"b"}]},{"c":[{"image":"c"}]}]}' > nested.json
jpx -c 'pods[*].c[*].image' -f nested.json
jpx -c 'pods[].c[].image' -f nested.json
```

```text
[["a","b"],["c"]]
["a","b","c"]
```

## Literals and types in comparisons

A comparison between different types never matches. `` `1` `` is a number,
`` `"1"` `` is a string, and a bare word is a field name. Values passed with
`--arg` are strings; use `--argjson` for numbers and booleans.
`jpx --skills shell-quoting` covers the shell side of this.

A double-quoted word is also a field name, not a string, unlike in jq or SQL.
`ns == "prod"` compares `ns` with a field called `prod`, so it matches nothing.
jpx prints a hint on stderr when that leaves an empty result. Write the string
as `` `"prod"` `` or `'prod'`:

```sh
jpx -c 'items[?ns == "prod"].name' -f pods.json 2>&1
jpx -c "items[?ns == 'prod'].name" -f pods.json
```

```text
jpx: hint: "prod" is a field name in JMESPath, not a string; for the string, write `"prod"` (backticks) or 'prod'
[]
["api-7f9","worker-2c1"]
```

## Read parse errors

Parse errors point at the failing position and often suggest a fix. An unknown
function lists similar names. Errors go to stderr with exit status 1:

```sh
jpx 'items[?restarts > `1`' -f pods.json 2>&1 || true
```

```text
jpx: Parse error: Expected ']' -- found Eof
items[?restarts > `1`
                     ^

Hint: Missing 1 closing bracket(s) ']'. Check that all '[' have matching ']'.
```

## Inspect the expression

`--explain` prints how jpx parsed an expression, which shows where a pipe or
projection actually applies:

```sh
jpx --explain 'items[?restarts > `1`].name'
```

```text
Expression: items[?restarts > `1`].name
=======================================

Projection (map over array):
  source:
    ├─ Field: items
  project:
    ├─ Filter condition ([?...]):
      predicate:
        ├─ Comparison: >
          left:
            ├─ Field: restarts
          right:
            ├─ Literal: `1`
      then:
        ├─ Field: name

```

`-v` adds input size and timing on stderr. `--debug` prints the effective
settings and environment. For `.jpx` libraries, `jpx -Q file.jpx --check`
validates every query; see `jpx --skills query-libraries`.

## Save this skill

To keep a local copy, run from the directory where you want a `skills` folder:

```sh
mkdir -p skills/jpx-debugging-queries
jpx --skills debugging-queries > skills/jpx-debugging-queries/SKILL.md
```

The output is this entire standalone skill, including YAML frontmatter. Place
the `jpx-debugging-queries` folder in your agent's supported skill directory to
install it. No companion files or network access are required.
