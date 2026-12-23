# Changelog

All notable changes to `tpt-civil-boq` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-boq` to `tpt-civil-boq` (library `tpt_civil_boq`). Update imports from
  `civil_boq`.
- Currency-neutral: rate keys and labels come from the profile, not from this crate.

### Added

- Indicative bill of quantities: lines, totals, the `RateCatalogue` trait, and `build_boq`
  (commit history: `civil-boq: indicative bill of quantities`).
- `round2` with the same tie rule as the JavaScript prototype.
