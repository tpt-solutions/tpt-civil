# Changelog

All notable changes to `tpt-civil-cli` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- `--explain` also lists the formulas behind the derived numbers, with the inputs substituted in
  (`Formula` from `tpt-civil-standards`). `explain` now takes the formula list as a third argument.

### Changed

- Renamed from `civil-cli` to `tpt-civil-cli` (library `tpt_civil_cli`). Update imports from
  `civil_cli`.
- Every app uses this crate for its command line. The duplicate argument parsers were removed.
- `parse_toml` and the retaining wall input errors use `input_error`, so they carry the hint. The crate depends on `sha2` 0.10 (MIT or Apache-2.0).

### Added

- Shared flags: `--format`, `--out`, `--standards`, `--input`, `--as-of`, `-h`/`--help`
  (commit `05802d6`).
- `--as-of` on every app, and `--explain` (commits `956881a`, `336815c`).
- `design_basis`: a SHA-256 over the app, tool version, report date, flags, input file and standards in use. `text_with_basis` and `json_with_basis` stamp it on a report. `require_out_for_pdf` refuses a PDF to the terminal.
- `input_error`, `did_you_mean` and `edit_distance`: an unknown key in an input file gets a "did you mean" hint.

