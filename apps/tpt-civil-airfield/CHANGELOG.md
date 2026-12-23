# Changelog

All notable changes to `tpt-civil-airfield` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- Subgrade CBR (`cbr_percent`, 2 to 15) and annual movements (`annual_movements`, 100 to 100 000)
  per surface. They scale the class thicknesses by a placeholder rule, factor
  `(ref CBR / CBR)^cbr_exponent x (movements / ref movements)^movement_exponent`, with the four
  parameters in the standards profile. Not a cited design method. The reference values give a
  factor of 1, so the reference thicknesses are unchanged. A layer pushed outside 50 to 1000 mm is
  an error.

### Changed

- Renamed from `airfield` to `tpt-civil-airfield` (library `tpt_civil_airfield`). The binary is
  still named `airfield`.
- Region-neutral standards profiles and currency-neutral output keys.
- Shared command-line handling through `tpt-civil-cli`, with `--as-of` and `--input`.

### Added

- Concept-level airfield pavement: runway and taxiway layers by aircraft class (Phase 7).
- Layer volumes from the shared `tpt-civil-pavement` crate.
- Input file with a template, and an example with a longer runway.
- `--format pdf --out FILE`: the text report as a PDF, with the same design basis.
- Every text report ends with a `Design basis:` line, and the JSON has a `design_basis` key. The basis is a SHA-256 over the inputs, the standards, the report date and the tool version (see `tpt-civil-cli`).

