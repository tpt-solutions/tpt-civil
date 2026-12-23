# Changelog

All notable changes to `tpt-civil-core` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- **Breaking (names only):** the crate was renamed from `civil-core` to `tpt-civil-core`. The
  directory is now `crates/tpt-civil-core` and the library is `tpt_civil_core`. Update imports
  from `civil_core` to `tpt_civil_core`. No item signatures changed.

### Added

- `AssetModel` trait: validate, then derive, with no I/O in derivation (commit `17740fb`).
- `ValidationError`, a typed `thiserror` enum that names the rejected field.
- `validate` helpers: `check_range`, `clamp_range` (opt-in) and `check_choice`.
- `pareto` module: `Sense`, `dominates` and `pareto_front`, ported from the JavaScript prototype
  and covered by tests.
