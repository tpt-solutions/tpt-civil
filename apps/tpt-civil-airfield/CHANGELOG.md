# Changelog

All notable changes to `tpt-civil-airfield` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `airfield` to `tpt-civil-airfield` (library `tpt_civil_airfield`). The binary is
  still named `airfield`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level airfield pavement: runway and taxiway layers by aircraft class (Phase 7).
- Layer volumes from the shared `tpt-civil-pavement` crate.
- Input file with a template, and an example with a longer runway.
