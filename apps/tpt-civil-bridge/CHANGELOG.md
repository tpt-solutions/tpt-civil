# Changelog

All notable changes to `tpt-civil-bridge` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `bridge` to `tpt-civil-bridge` (library `tpt_civil_bridge`). The binary is still
  named `bridge`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level road bridge: spans, superstructure, substructure, bearings and an indicative BOQ
  (Phase 3).
- Input file with a template, and examples including a box girder (`40 60 40 m` spans).
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

