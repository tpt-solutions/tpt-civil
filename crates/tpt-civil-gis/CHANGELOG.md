# Changelog

All notable changes to `tpt-civil-gis` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-gis` to `tpt-civil-gis` (library `tpt_civil_gis`). Update imports from
  `civil_gis`.

### Added

- Site-data adapter for chainage and survey CSV files. No network access and no coordinate
  transformation.
- Used by the tunnel app's `--ground` and `--survey` flags (commit `0a6c7cf`).
- `SiteContext` labels for the coordinate system and datum, printed in reports.
