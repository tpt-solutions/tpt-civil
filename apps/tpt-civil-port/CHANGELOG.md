# Changelog

All notable changes to `tpt-civil-port` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `port` to `tpt-civil-port` (library `tpt_civil_port`). The binary is still named
  `port`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level wharf: pile grid, deck, fender units and in-situ dredging (Phase 7).
- Input file with a template, and an example with a deeper berth.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

