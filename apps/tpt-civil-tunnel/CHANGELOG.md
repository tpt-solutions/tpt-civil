# Changelog

All notable changes to `tpt-civil-tunnel` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `tunnel` to `tpt-civil-tunnel` (library `tpt_civil_tunnel`). The binary is still
  named `tunnel`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level bored versus cut-and-cover tunnel on the shared linear geometry (Phase 6).
- Site line from a ground profile or a survey file, through `--ground` and `--survey`
  (commit `0a6c7cf`).
- Input file with a template, and an example with a circular bore.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

