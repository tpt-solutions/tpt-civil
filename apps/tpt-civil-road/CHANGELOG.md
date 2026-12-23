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
