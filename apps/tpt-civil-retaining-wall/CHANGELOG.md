# Changelog

All notable changes to `tpt-civil-retaining-wall` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `retaining-wall` to `tpt-civil-retaining-wall` (library `tpt_civil_retaining_wall`).
  The binary is still named `retaining-wall`, so existing commands work.
- Region-neutral: the standards come from a profile, and the currency is a field in the JSON
  report.
- Shared command-line handling through `tpt-civil-cli`, with `--input` TOML files and `--as-of`.

### Added

- Rust port of the concept model, with a CLI and golden tests (ported from the JavaScript
  prototype, which has since been removed).
- Concept-level cantilever and gravity sizing, with an indicative NZ bill of quantities.
- Optional sloping backfill, groundwater and cantilever batter, off by default.
- Generic placeholder profile and currency-neutral rate keys.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

