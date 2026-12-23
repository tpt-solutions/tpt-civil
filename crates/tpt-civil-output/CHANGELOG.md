# Changelog

All notable changes to `tpt-civil-output` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-output` to `tpt-civil-output` (library `tpt_civil_output`). Update imports
  from `civil_output`.
- The PDF writer and the XLSX column names no longer call `expect`. The output is the same.
- `golden::check_golden` returns a `GoldenError` when a JSON value cannot be written, instead of panicking.

### Added

- CSV table writer and the golden-output harness (`TPT_UPDATE_GOLDEN`).
- PDF text writer with the caveat and "not checked" list on page 1.
- DXF R2000 writer for closed polylines, in metres.
- XLSX BOQ writer: a dependency-free stored zip with inline strings.
- `pdf::text_report_pdf`: a plain-text report as a PDF, with the title and section headings bold and long lines wrapped. Every app uses it for `--format pdf`.
- `json_diff` module (moved from the `civil` tool): `diff` lists changed, added and removed values by path.

