---
name: jpx-large-documents
description: Work with large JSON documents without reading them. Use when an API response, export, or command output is too big to print, when a slow or changing command should run only once, or when you need a document's structure before writing queries.
---

# Query large documents by their schema

Printing a large document puts all of it into the conversation. Instead, save
it once, read its schema, and query only the fields you need. The document
stays on disk; only the schema and the query results are printed.

Run the examples in order in one scratch directory. Each `text` block shows
exactly what the example prints.

## Save the document and read its schema

`--cache` saves the input and prints a handle. Pipe a command into it
(`h=$(gh api ... | jpx --cache)`) so the command runs once, or cache a file.
`--from` reads the saved document back; `--schema` describes it instead of
printing it:

```sh
cat > orders.json <<'JSON'
{"orders":[
 {"id":101,"customer":{"name":"Ada","tier":"gold"},"total":42.5,"lines":[{"sku":"A1","qty":2}],"coupon":null},
 {"id":102,"customer":{"name":"Lin"},"total":19,"lines":[{"sku":"B7","qty":1},{"sku":"A1","qty":1}]},
 {"id":103,"customer":{"name":"Omar","tier":"silver"},"total":7.25,"lines":[],"coupon":"SAVE5"}],
 "next_page":null}
JSON
h=$(jpx --cache -f orders.json)
echo "$h"
jpx --from "$h" --schema -S -c
```

```text
5340589ea600
{"properties":{"next_page":{"type":"null"},"orders":{"items":{"properties":{"coupon":{"type":["null","string"]},"customer":{"properties":{"name":{"type":"string"},"tier":{"type":"string"}},"required":["name"],"type":"object"},"id":{"type":"integer"},"lines":{"items":{"properties":{"qty":{"type":"integer"},"sku":{"type":"string"}},"required":["qty","sku"],"type":"object"},"type":"array"},"total":{"type":"number"}},"required":["customer","id","lines","total"],"type":"object"},"type":"array"}},"required":["next_page","orders"],"type":"object"}
```

Read it as a map of the document. Every element of `orders` was merged:
`coupon` and `customer.tier` are missing from `required` because some orders
lack them, `coupon` is sometimes null, and `total` mixes integers and
decimals, so it is a `number`. `-S` sorts keys so the output is stable.

The handle comes from the content, so the same data always gets the same
handle, and caching it again reuses the saved copy. A unique prefix of four or
more digits works with `--from`.

## Narrow the schema

For a deep document, describe one part at a time by adding an expression:

```sh
jpx --from 5340589ea600 --schema -S -c 'orders[].customer'
```

```text
{"items":{"properties":{"name":{"type":"string"},"tier":{"type":"string"}},"required":["name"],"type":"object"},"type":"array"}
```

Describe an array of elements (`orders[].customer`), not one element
(`orders[0].customer`): a single element shows only the fields it happens to
have.

## Maps

When an object's keys are data, such as feature names, labels, or IDs, listing
every key would make the schema grow with the data. An object with more than
20 distinct keys whose values share one type is described as a map instead:
`additionalProperties` is the schema of every value, `propertyNames.examples`
shows the first few keys in sorted order, and `description` counts them:

```sh
{ printf '{"name":"demo","features":{"default":[]'
  for i in $(seq 1 24); do printf ',"f%s":["dep%s"]' "$i" "$i"; done
  printf '}}\n'; } > crate.json
jpx --schema -S -c -f crate.json
```

```text
{"properties":{"features":{"additionalProperties":{"items":{"type":"string"},"type":"array"},"description":"25 distinct keys","propertyNames":{"examples":["default","f1","f10","f11","f12"]},"type":"object"},"name":{"type":"string"}},"required":["features","name"],"type":"object"}
```

Query a map's keys with `keys(...)` and its values with `values(...)` or
`features.default`:

```sh
jpx -c 'length(keys(features))' -f crate.json
```

```text
25
```

## Query only what you need

Write queries from the schema. Counts, projections, and filters print a few
values instead of the document:

```sh
jpx --from 5340589ea600 -c 'length(orders)'
jpx --from 5340589ea600 -c 'orders[?customer.tier].{id: id, tier: customer.tier}'
jpx --from 5340589ea600 -c 'orders[].lines[].sku | unique(@)'
jpx --from 5340589ea600 -c 'sum(orders[].total)'
```

```text
3
[{"id":101,"tier":"gold"},{"id":103,"tier":"silver"}]
["A1","B7"]
68.75
```

To see real values, print a slice such as `orders[:2]` rather than the whole
array. `--stats` also works with `--from`, and like `--schema` it describes
the result when given an expression: `jpx --from 5340589ea600 --stats 'orders'`.

## List paths

`--paths --distinct` prints each path once, with `[]` for array indices and
`*` for the keys of a map, so it stays short however many elements there are.
`--types` adds the schema's types, and `--values` the first value seen:

```sh
jpx --from 5340589ea600 --paths --distinct --types | sort
```

```text
.                       object
next_page               null
orders                  array
orders[]                object
orders[].coupon         null|string
orders[].customer       object
orders[].customer.name  string
orders[].customer.tier  string
orders[].id             integer
orders[].lines          array
orders[].lines[]        object
orders[].lines[].qty    integer
orders[].lines[].sku    string
orders[].total          number
```

Add an expression to list the paths of one part, such as
`jpx --from 5340589ea600 --paths --distinct 'orders[].lines'`. Plain `--paths`
prints one line per array element, which for a large document can be longer
than the document's schema.

## One step when you need the schema now

With an expression or `--schema`, `--cache` prints that output and reports the
handle on stderr, so one command saves the document and shows its shape:

```sh
jpx --cache --schema -S -c 'orders[].lines[]' -f orders.json 2>/dev/null
```

```text
{"items":{"properties":{"qty":{"type":"integer"},"sku":{"type":"string"}},"required":["qty","sku"],"type":"object"},"type":"array"}
```

Without `2>/dev/null` it also prints
`jpx: cached 333 bytes as 5340589ea600; query it with --from 5340589ea600`.

## NDJSON and many files

`--cache -s` saves NDJSON as one array. To describe a stream without saving
it, use `--stream --schema`, which merges one schema across all lines;
`--per-file --schema` merges across files.

## Housekeeping

`jpx --cache-list` shows each saved document's handle, size, last use, and
path; `doc.json` and `schema.json` sit in that directory. Entries unused for 7
days are removed, the cache stays under 1 GiB, and `jpx --cache-clean`
removes everything. The cache lives in `$JPX_CACHE_DIR`, else
`$XDG_CACHE_HOME/jpx`, else `~/.cache/jpx`.

## Save this skill

To keep a local copy, run from the directory where you want a `skills` folder:

```sh
mkdir -p skills/jpx-large-documents
jpx --skills large-documents > skills/jpx-large-documents/SKILL.md
```

The output is this entire standalone skill, including YAML frontmatter. Place
the `jpx-large-documents` folder in your agent's supported skill directory to
install it. No companion files or network access are required.
