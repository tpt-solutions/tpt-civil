# Changelog

All notable changes to `tpt-civil-drainage` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `drainage` to `tpt-civil-drainage` (library `tpt_civil_drainage`). The binary is
  still named `drainage`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level stormwater: rational runoff, gravity pipe network, and detention pond (Phase 4).
- Input file with a template that reproduces the reference model.
- Example with detention removed.
