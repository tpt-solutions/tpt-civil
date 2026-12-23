# Changelog

All notable changes to `tpt-civil` are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed

- Renamed the package from `civil` to `tpt-civil`, and the directory to `tools/tpt-civil`. The
  binary is still named `civil`, so `civil profile check`, `civil new` and the other commands
  are unchanged.
- `diff` moved to `tpt-civil-output` (`json_diff`). The sweep runs share one runner, `evaluate` and `run_json`.
- `civil` depends on `tpt-civil-output`, `tpt-civil-project` and `serde`.
- `corridor`: optional `length_path` reads an app's length and fails when it differs from the declared
  chainage by more than 0.5 m. `total_path` can name a sub-total (`boq.by_asset.culvert`); the currency
  is read from the BOQ object that holds it.

### Added

- `civil apps`, `civil profile check` (with `--strict`), `civil new APP` and `civil init-region`
  (commit `5735e05`).
- `civil new` for every app (commit `2e85e2d`).
- `civil diff`: compares two saved JSON reports and exits 1 on any change (commit `2e85e2d`).
- `civil sweep`: varies one input over a range and lists the Pareto set over named objectives.
- Review-date policy in `profile check`: a review date more than 12 months old is an error.
- `profile status` (with `--due-within DAYS`), `run APP`, `tornado`, `corridor FILE`, and `project wrap|check|run`.
- `sweep --vary2 KEY --from2 A --to2 B --steps2 N`: a two-input grid. Its JSON gains a `second` key and each run may have `value2`.
- `init-region` writes an `owner` field on every value and lists the values still to fill in.
- Input errors for the sweep and the corridor name the file and the line.

