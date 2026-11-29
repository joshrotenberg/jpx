---
name: jpx-output-tables
description: Print JSON query results as tables, CSV, or TSV with jpx. Use when an array of objects should be read by a person, pasted into a document or spreadsheet, or fed to column-based tools like sort, cut, or awk.
---

# Print results as tables, CSV, or TSV

`-t`/`--table`, `--csv` and `--tsv` turn an array of objects into rows: one
row per object, one column per field. Shape the rows with the expression
first, then pick the format.

Run the examples in order in one scratch directory. Each `text` block shows
exactly what the example prints.

## Choose the columns

Nested fields become dot-notation columns such as `node.zone`. Without
`--columns`, column order depends on how jpx was built, so name the columns
whenever the order matters. `--columns` selects and orders columns in
one step:

```sh
cat > pods.json <<'JSON'
{"items":[{"name":"api-7f9","ns":"prod","status":"Running","restarts":0,"node":{"name":"n1","zone":"a"}},
 {"name":"worker-2c1","ns":"prod","status":"CrashLoopBackOff","restarts":14,"node":{"name":"n2","zone":"b"}},
 {"name":"web-9d0","ns":"dev","status":"Running","restarts":2,"node":{"name":"n1","zone":"a"}}]}
JSON
jpx --csv --columns name,node.zone,restarts 'items' -f pods.json
```

```text
name,node.zone,restarts
api-7f9,a,0
worker-2c1,b,14
web-9d0,a,2
```

`-S`/`--sort-keys` sorts the columns alphabetically instead, which keeps every
field:

```sh
jpx -S --csv 'items' -f pods.json
```

```text
name,node.name,node.zone,ns,restarts,status
api-7f9,n1,a,prod,0,Running
worker-2c1,n2,b,prod,14,CrashLoopBackOff
web-9d0,n1,a,dev,2,Running
```

## Filter and rename before formatting

The expression decides the rows and the column names. A multiselect hash
renames fields; a filter drops rows:

```sh
jpx --csv --columns pod,zone \
  'items[?restarts > `1`].{pod: name, zone: node.zone}' -f pods.json
```

```text
pod,zone
worker-2c1,b
web-9d0,a
```

## Tables for people

`-t` prints an aligned table. `--table-style` chooses the borders: `markdown`
pastes into GitHub and docs, `ascii` and `plain` suit logs, and the default
uses Unicode box drawing:

```sh
jpx -t --table-style markdown --columns ns,name,status \
  'sort_by(items, &ns)' -f pods.json
```

```text
| ns   | name       | status           |
|------|------------|------------------|
| dev  | web-9d0    | Running          |
| prod | api-7f9    | Running          |
| prod | worker-2c1 | CrashLoopBackOff |
```

## TSV for shell tools

TSV keeps commas inside values intact and splits cleanly with `cut` and `awk`.
Every format prints a header row first:

```sh
jpx --tsv --columns name,restarts 'items' -f pods.json | awk -F '\t' 'NR > 1 && $2 > 1 { print $1 }'
```

```text
worker-2c1
web-9d0
```

## Uneven rows, arrays, and quoting

A field missing from some objects leaves an empty cell. An array value is
written as JSON in one cell. CSV quotes values that contain commas or quotes:

```sh
printf '%s\n' '[{"id":1,"tags":["a","b"]},{"id":2,"note":"x, \"y\""}]' |
  jpx --csv --columns id,note,tags '@'
```

```text
id,note,tags
1,,"[""a"",""b""]"
2,"x, ""y""",
```

To spread an array across rows instead, project it in the expression, for
example `[].tags[]`, or use `--per-file` or `--stream` for many inputs.

## When the result is not an array of objects

A single object prints as one row. An array of scalars prints one value per
line, so `-l -r` is the better choice for a plain list. An empty array prints
nothing with `--csv` and `--tsv`. `--csv` and `--tsv` cannot be combined with
`-l`.

## Save this skill

To keep a local copy, run from the directory where you want a `skills` folder:

```sh
mkdir -p skills/jpx-output-tables
jpx --skills output-tables > skills/jpx-output-tables/SKILL.md
```

The output is this entire standalone skill, including YAML frontmatter. Place
the `jpx-output-tables` folder in your agent's supported skill directory to
install it. No companion files or network access are required.
