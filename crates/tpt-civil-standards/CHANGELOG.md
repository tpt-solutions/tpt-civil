# Changelog

All notable changes to `tpt-civil-standards` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- `Formula` (quantity and expression text), for the formulas behind derived numbers shown by
  `--explain`.

### Changed

- Renamed from `civil-standards` to `tpt-civil-standards` (library `tpt_civil_standards`).
  Update imports from `civil_standards`.
- Region-neutral currency and profile metadata: `[meta]` holds the region, currency and tax
  label, so no code assumes one country.

### Added

- `StandardsSet` with provenance (value, unit, source, clause, `date_checked`), loaded from TOML.
- `stale_warnings`: warns when a rate's review date is empty or more than 12 months old.
- `Date`: `YYYY-MM-DD` parsing, `today_utc()` and `add_months()`.
- `explain()` for the `--explain` flag of every app.
- `Provenanced.owner`: optional, defaults to empty. Shown by `civil profile status` and `civil init-region`.
- `Date::add_days`, with tests (crosses months, years and leap days).

