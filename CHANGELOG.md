# Changelog

Changes to the project as a whole. Each crate, app and tool keeps its own `CHANGELOG.md`. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- `schemas/`: a JSON Schema (draft 2020-12) for each app's `--input` file, with the keys, types
  and numeric bounds the parser enforces. Templates validate against them. The README lists the
  rules a schema cannot express.
- Dam and culvert: the weir's range checks (flow, design head, contractions) now run before the
  weir is designed, and the dam rejects more than two contracted ends. Both were written but never
  applied to the program's inputs.
- `civil profile status`: each value's state (reviewed, due soon, over 12 months, not reviewed,
  placeholder), review date, owner and source. `--due-within DAYS` exits 1 when a value is due.
- Owners: a value may carry an `owner`. `civil init-region` adds the field and lists the values
  still to fill in.
- `civil run APP`, `civil tornado`, `civil corridor`, `civil project wrap|check|run`, and a second
  input for `civil sweep` (`--vary2`, a grid).
- PDF output for every app (`--format pdf --out FILE`), with the same text as the text report.
- A design basis (SHA-256) on every text and JSON report, and in every PDF.
- "Did you mean" hints for an unknown key in an input file.
- A web page that can start from an example, downloads JSON and CSV, shows the "Not checked" list
  beside the report, and outlines the fields a check rejects.
- `tpt-civil-wasm`: the report routes in WebAssembly, for a static page with no server.
- `tpt-civil-mcp` (`civil-mcp`): a Model Context Protocol server with five tools.
- Scenario packs (`examples/scenarios/`), a corridor example, tutorials, a cookbook, a glossary, a
  reviewer sign-off template and a good-first-issues list.
- Issue templates; a `justfile`; a pre-commit hook; a weekly
  review-dates workflow; a Pages workflow; a WebAssembly build in CI.

### Changed

- The JSON diff moved from `civil` to `tpt-civil-output` (`json_diff`), so the MCP server can use it.
- `civil sweep` runs share one runner; its JSON has a `second` key and each run may have `value2`.
- `tpt-civil-project`: `Project::to_json_string` now returns a `Result`.
- The `expect` calls in production code (seven sites) now return errors. Output is unchanged.

### Notes

- Contributions are by issue only; pull requests are not accepted (see CONTRIBUTING.md).
