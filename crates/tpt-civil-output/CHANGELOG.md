# Changelog

All notable changes to `tpt-civil-output` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-output` to `tpt-civil-output` (library `tpt_civil_output`). Update imports
  from `civil_output`.

### Added

- CSV table writer and the golden-output harness (`TPT_UPDATE_GOLDEN`).
- PDF text writer with the caveat and "not checked" list on page 1.
- DXF R2000 writer for closed polylines, in metres.
- XLSX BOQ writer: a dependency-free stored zip with inline strings.
