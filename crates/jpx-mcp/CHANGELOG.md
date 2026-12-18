# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.3](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.8.2...jpx-mcp-v0.8.3) - 2026-12-18

### Other

- update Cargo.toml dependencies

## [0.8.2](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.8.1...jpx-mcp-v0.8.2) - 2026-11-30

### Other

- release v0.8.1 ([#393](https://github.com/joshrotenberg/jpx/pull/393))

## [0.8.1](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.8.0...jpx-mcp-v0.8.1) - 2026-11-30

### Other

- update Cargo.lock dependencies

## [0.8.0](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.7.2...jpx-mcp-v0.8.0) - 2026-11-30

### Added

- *(engine)* rank function search by keywords ([#381](https://github.com/joshrotenberg/jpx/pull/381))

## [0.7.2](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.7.1...jpx-mcp-v0.7.2) - 2026-11-30

### Fixed

- *(mcp)* mark merge and patch read-only ([#375](https://github.com/joshrotenberg/jpx/pull/375))

## [0.7.0](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.6.0...jpx-mcp-v0.7.0) - 2026-11-29

### Changed

- [**breaking**] `format_date` and the other datetime functions return null outside years -9999 through 9999, follow jiff's bundled time zone database (including DST after 2099), parse a leap second as `:59`, and return null for offsets of 24 hours or more, which used to panic ([#359](https://github.com/joshrotenberg/jpx/pull/359))
- jpx-core, jpx-engine, jpx, and jpx-mcp now share one version, set in the workspace manifest; this release brings them all to 0.7.0

### Other

- move the documentation site from MkDocs to mdbook ([#361](https://github.com/joshrotenberg/jpx/pull/361))

## [0.6.0](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.5.3...jpx-mcp-v0.6.0) - 2026-11-29

### Changed

- [**breaking**] this version marks the removal shipped in 0.5.3 ([#347](https://github.com/joshrotenberg/jpx/pull/347)): `register_tools`, `query_tools`, `similar_tools`, `unregister_discovery`, `list_discovery_servers`, `list_discovery_categories`, `define_query`, `get_query`, `delete_query`, `list_queries`, and `run_query` are no longer available, and `engine_info` no longer takes `include_schema` or `include_index_stats`
- `infer_schema` merges every array element ([#351](https://github.com/joshrotenberg/jpx/pull/351))

### Other

- update Cargo.lock dependencies

## [0.5.3](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.5.2...jpx-mcp-v0.5.3) - 2026-11-29

### Other

- *(mcp)* trim jpx-mcp to the no-shell tool set ([#347](https://github.com/joshrotenberg/jpx/pull/347))

## [0.5.2](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.5.1...jpx-mcp-v0.5.2) - 2026-11-02

### Added

- *(mcp)* add bounded structural inspection ([#287](https://github.com/joshrotenberg/jpx/pull/287))
- *(mcp)* add typed JSON evaluation envelopes ([#285](https://github.com/joshrotenberg/jpx/pull/285))
- resolve prioritized CLI and MCP backlog ([#253](https://github.com/joshrotenberg/jpx/pull/253))

### Fixed

- parse JSON floats with correctly rounded binary64 conversion ([#271](https://github.com/joshrotenberg/jpx/pull/271))
- validate nanoid size before allocation ([#282](https://github.com/joshrotenberg/jpx/pull/282))
- preserve exact random integer bounds ([#279](https://github.com/joshrotenberg/jpx/pull/279))
- report effective let-expression support ([#273](https://github.com/joshrotenberg/jpx/pull/273))
- preserve exact numeric comparisons across query operations ([#268](https://github.com/joshrotenberg/jpx/pull/268))

### Other

- make agent recipes correct and executable ([#269](https://github.com/joshrotenberg/jpx/pull/269))
- *(deps)* bump rand from 0.8.7 to 0.9.5 ([#230](https://github.com/joshrotenberg/jpx/pull/230))

### Added

- add `evaluate_json` and `batch_evaluate_json` tools that evaluate against
  native JSON input values (up to 50 MiB) and return versioned
  `structuredContent` envelopes; arguments must be a JSON object with named
  fields ([#261](https://github.com/joshrotenberg/jpx/issues/261))
- add an `inspect` tool that returns a bounded JSON Pointer preview of a
  document's structure, with `max_depth`, `max_paths`, `array_sample`, and
  `max_bytes` limits and an `omitted` report of what was skipped
  ([#262](https://github.com/joshrotenberg/jpx/issues/262))

### Security

- disable `evaluate_file` over HTTP by default and add repeatable canonical
  allowed-root policies that reject canonical-path symlink escapes, validate
  opened regular files, and report the active policy through `engine_info`
  ([#234](https://github.com/joshrotenberg/jpx/issues/234))

## [0.5.1](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.5.0...jpx-mcp-v0.5.1) - 2026-08-13

### Fixed

- prepare the 0.5.1 point release ([#225](https://github.com/joshrotenberg/jpx/pull/225))

## [0.5.0](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.4.4...jpx-mcp-v0.5.0) - 2026-06-11

### Added

- add batch introspection (describe_functions + batch_describe MCP tool) ([#213](https://github.com/joshrotenberg/jpx/pull/213))

### Fixed

- bound MCP resource usage on untrusted input ([#204](https://github.com/joshrotenberg/jpx/pull/204))
- [**breaking**] config strict-merge now honors later layers in both directions ([#202](https://github.com/joshrotenberg/jpx/pull/202))

### Other

- release prep -- refresh counts, fix Python module, add library crate READMEs ([#215](https://github.com/joshrotenberg/jpx/pull/215))
- refresh stale function counts, wire config color, drop dead code ([#206](https://github.com/joshrotenberg/jpx/pull/206))

## [0.4.4](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.4.3...jpx-mcp-v0.4.4) - 2026-03-16

### Added

- upgrade tower-mcp to 0.8 and add title field to all MCP tools ([#173](https://github.com/joshrotenberg/jpx/pull/173))

## [0.4.2](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.4.1...jpx-mcp-v0.4.2) - 2026-02-11

### Other

- updated the following local packages: jpx-engine

## [0.4.1](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.4.0...jpx-mcp-v0.4.1) - 2026-02-11

### Other

- update Cargo.lock dependencies

## [0.4.0](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.1.4...jpx-mcp-v0.4.0) - 2026-02-08

### Added

- add suggest_function MCP tool ([#91](https://github.com/joshrotenberg/jpx/pull/91))
- strict mode rejects let expressions + MCP engine_info ([#89](https://github.com/joshrotenberg/jpx/pull/89))
- wire EngineConfig into jpx-mcp server ([#54](https://github.com/joshrotenberg/jpx/pull/54))
- structured errors, explain tool, and improved error messages ([#42](https://github.com/joshrotenberg/jpx/pull/42))

### Fixed

- strict mode reporting in engine_info and validate (#92, #93) ([#94](https://github.com/joshrotenberg/jpx/pull/94))

### Other

- consolidate MCP discovery/registration tools (32 -> 29) ([#79](https://github.com/joshrotenberg/jpx/pull/79))
- unify jpx and jpx-mcp versioning at 0.4.0 ([#76](https://github.com/joshrotenberg/jpx/pull/76))
- add missing metadata to workspace Cargo.toml files ([#75](https://github.com/joshrotenberg/jpx/pull/75))
- upgrade tower-mcp 0.3 to 0.5, remove mock-mcp-server, expand test coverage ([#59](https://github.com/joshrotenberg/jpx/pull/59))
- bump MSRV to 1.90 ([#68](https://github.com/joshrotenberg/jpx/pull/68))

## [0.1.4](https://github.com/joshrotenberg/jpx/compare/jpx-mcp-v0.1.3...jpx-mcp-v0.1.4) - 2026-02-03

### Added

- improve jpx-mcp server with CLI, HTTP transport, and tests ([#19](https://github.com/joshrotenberg/jpx/pull/19))

## [0.1.3](https://github.com/joshrotenberg/jpx/compare/jpx-server-v0.1.2...jpx-server-v0.1.3) - 2026-02-03

### Added

- initial jpx repository
