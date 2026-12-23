# Changelog

All notable changes to `tpt-civil-pavement` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-pavement` to `tpt-civil-pavement` (library `tpt_civil_pavement`). Update
  imports from `civil_pavement`.

### Added

- Shared pavement layers, extracted from the road app (Phase 7 preparation). Thicknesses are
  checked against `LAYER_RANGE_MM` and volumes are returned per layer.
- Used by the airfield app.
