# Changelog

All notable changes to `tpt-civil-dam-culvert` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `dam-culvert` to `tpt-civil-dam-culvert` (library `tpt_civil_dam_culvert`). The
  binary is still named `dam-culvert`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level culvert, weir and small dam, in one report and one BOQ (Phase 5).
- Input file with a template that reproduces the reference model.
- Example input for a larger design flood.
