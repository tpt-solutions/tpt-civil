# Changelog

All notable changes to `tpt-civil-water-supply` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `water-supply` to `tpt-civil-water-supply` (library `tpt_civil_water_supply`). The
  binary is still named `water-supply`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level reservoir-fed distribution with pump and storage (Phase 4).
- Pump selection, fire-flow check, pressure-reducing valve need, and population demand
  (commit `6d50c51`).
- Input file with a template, and an example with a higher reservoir.
