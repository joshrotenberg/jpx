# jpx agent instructions

jpx queries and transforms JSON using JMESPath, with extension functions and
reusable query libraries. These instructions ship inside the binary and work
offline, without reading stdin or configuration.

## Shipped topics

- `pipelines`: filter, reshape, and count JSON from commands and files;
  NDJSON, plain text lines, shell loops and conditionals.
- `query-libraries`: create, validate, and run named queries in `.jpx` files.
- `shell-quoting`: keep backticks, `$variables` and quotes intact; pass shell
  values with `--arg`/`--argjson`; diagnose filters that return `[]`.
- `output-tables`: tables, CSV, and TSV; choose and order columns.
- `debugging-queries`: why a query returns `[]` or nothing; see real field
  names and types; read parse errors.
- `large-documents`: save output once with `--cache`, read its `--schema`,
  query it with `--from`.

Read a complete, installable topic with `jpx --skills <topic>`, such as
`jpx --skills pipelines`. Find topics with `jpx --skills search <words>`.
Use `jpx --skills` to return to this index. Add `--json` for pretty JSON or
`-c` for compact JSON; the `content` field contains the exact Markdown.

## Essential conventions

Pipe JSON in (`cmd | jpx 'expr'`) or name a file with `-f`. `-c` prints
compact JSON, `-l -r` prints one unquoted line per string, `--stream`
evaluates NDJSON line by line, and a null result prints nothing. Before
querying a large document, read its shape with `jpx --schema`; see
`large-documents`.

A `.jpx` library starts each query with `-- :name <query-name>`, optionally
followed by `-- :desc <description>`, then its JMESPath expression. Run a
named query with `jpx -Q library.jpx:query-name -f data.json`; validate the
library first with `jpx -Q library.jpx --check`.

JMESPath literals are backtick-delimited JSON, such as `` `true` `` or
`` `"active"` ``. In a shell, single-quote the whole expression so backticks
are not interpreted as command substitution, and pass shell values with
`--arg` (string) or `--argjson` (JSON) rather than splicing them in. When creating a library with
a heredoc, quote its delimiter (`<<'JPX'`) to preserve backticks and `$`.
The query-libraries topic includes a runnable fixture demonstrating both forms.
