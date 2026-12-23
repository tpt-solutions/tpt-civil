# Changelog

All notable changes to `tpt-civil-cli` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed from `civil-cli` to `tpt-civil-cli` (library `tpt_civil_cli`). Update imports from
  `civil_cli`.
- Every app uses this crate for its command line. The duplicate argument parsers were removed.

### Added

- Shared flags: `--format`, `--out`, `--standards`, `--input`, `--as-of`, `-h`/`--help`
  (commit `05802d6`).
- `--as-of` on every app, and `--explain` (commits `956881a`, `336815c`).
