# Changelog

All notable changes to `tpt-civil-linear` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-linear` to `tpt-civil-linear` (library `tpt_civil_linear`). Update imports
  from `civil_linear`.
- Raw geometry (`input` module) is checked by `build()`, so the file format and the reference
  model apply the same cross-checks.

### Added

- Horizontal alignment, vertical profile, cross-section templates, and earthworks quantities per
  chainage interval (Phase 2 road work).
- Used by the road and tunnel apps.
