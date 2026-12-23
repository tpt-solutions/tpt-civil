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
