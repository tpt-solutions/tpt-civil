# Changelog

All notable changes to `tpt-civil-road` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `road` to `tpt-civil-road` (library `tpt_civil_road`). The binary is still named
  `road`.
- Pavement layers now come from `tpt-civil-pavement`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level 2 km rural road: alignment, vertical profile, formation, pavement layers,
  earthworks and an indicative BOQ (Phase 2).
- Input file with a template that reproduces the reference model.
- Examples and reports, including a thicker-pavement change.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

