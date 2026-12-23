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
