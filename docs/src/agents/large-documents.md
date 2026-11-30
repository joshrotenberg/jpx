# Large Documents

Printing a large document puts all of it into an agent's context. Instead,
save the document once, read its schema, and query only the fields that are
needed. The document stays on disk; only the schema and results are printed.
`jpx --skills large-documents` has the full walkthrough with tested examples.

## Save, Describe, Query

`--cache` saves the input and prints a handle. `--from` reads it back, and
`--schema` describes a document instead of printing it:

```bash
h=$(gh api repos/joshrotenberg/jpx/issues | jpx --cache)
jpx --from "$h" --schema
jpx --from "$h" '[].{number: number, title: title}'
```

The command that produced the document runs once, and every later query reads
the saved copy. The handle comes from the content, so the same data always
gets the same handle. A unique prefix of four or more characters also works
with `--from`.

## Reading the Schema

`--schema` merges every element of every array, so the schema describes all
of the data, not just the first item:

```bash
printf '%s\n' '[{"id":1,"user":"ada"},{"id":2,"user":null,"tags":["x"]}]' | jpx --schema -S -c
```

```json
{"items":{"properties":{"id":{"type":"integer"},"tags":{"items":{"type":"string"},"type":"array"},"user":{"type":["null","string"]}},"required":["id","user"],"type":"object"},"type":"array"}
```

A field missing from some elements, such as `tags`, is not in `required`. A
field that is sometimes null has a type list. Add an expression to describe one
part of a document, such as `jpx --from "$h" --schema '[].user'`.

An object whose keys are data, such as feature names, labels, or IDs, is
described as a map when it has more than 20 distinct keys whose values share
one type: `additionalProperties` holds the schema of every value,
`propertyNames.examples` lists the first few keys in sorted order, and
`description` gives the number of keys. List the keys themselves with `keys(...)`.

## Without Saving

`cmd | jpx --schema` describes a document without saving it. `--stream
--schema` merges one schema across all NDJSON lines, and `--per-file --schema`
merges across files.

## The Cache

`jpx --cache-list` shows each saved document's handle, size, last use, and
path; `jpx --cache-clean` removes them all. Entries unused for 7 days are
removed, and the cache stays under 1 GiB. It lives in `$JPX_CACHE_DIR`, else
`$XDG_CACHE_HOME/jpx`, else `~/.cache/jpx`.
