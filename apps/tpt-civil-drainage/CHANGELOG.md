# Changelog

All notable changes to `tpt-civil-drainage` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `drainage` to `tpt-civil-drainage` (library `tpt_civil_drainage`). The binary is
  still named `drainage`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.
- A check that should always hold (a sized pipe, an outfall, a catalogue size) returns an error instead of panicking. Output is unchanged.

### Added

- Concept-level stormwater: rational runoff, gravity pipe network, and detention pond (Phase 4).
- Input file with a template that reproduces the reference model.
- Example with detention removed.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

