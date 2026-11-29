# jpx plugin

The jpx skill tells an agent when to reach for the local jpx CLI to query and
reshape JSON, and points it at `jpx --skills`, where the binary serves task
recipes and conventions matched to its own version. The plugin carries no MCP
server; it needs `jpx` on PATH.

Install or refresh it from the binary:

```sh
jpx --plugin install --dry-run
jpx --plugin install                 # Claude Code and Codex
jpx --plugin install --host claude   # or --host codex
jpx --plugin status
jpx --plugin uninstall
```

The installer writes the package and a local marketplace named `jpx-local` to
`$XDG_DATA_HOME/jpx` (default `~/.local/share/jpx`), then registers them with
each host's own CLI. Reload plugins or start a new host session afterward.
Re-run `jpx --plugin install` from an upgraded binary to refresh the package.
