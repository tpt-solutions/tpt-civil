# Contributing

Read [README.md](README.md) and [spec.txt](spec.txt) first. The spec records the decisions (units,
licences, scope). Changes to `crates/tpt-civil-core` need a release note (see
[docs/release-checklist.md](docs/release-checklist.md)).

## How to contribute

Contributions are by issue only. Open an issue to report a bug, propose a feature or change, or
send a source, correction or review comment. Pull requests are not accepted. Use the templates in
[.github/ISSUE_TEMPLATE](.github/ISSUE_TEMPLATE/): bug, feature, data correction, new app and new
region. New here? Pick one of the [good first issues](docs/good-first-issues.md).

Security problems are not public issues: see [SECURITY.md](SECURITY.md).

## Tools for contributors

- `just check` runs the checks CI runs (format, clippy, tests, every bundled profile). `just` lists
  the other tasks, including `just examples` (regenerate the reports) and `just golden`. Without
  `just`, the commands are in the justfile.
- A pre-commit hook runs the format and lint checks before each commit. Install it once:

      cp tools/pre-commit .git/hooks/pre-commit

  On Windows, Git runs the hook through its own shell, so the copy works without `chmod`.

If an issue is about a failing check, first run the checks CI runs:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Golden outputs change only through `TPT_UPDATE_GOLDEN=1 cargo test --workspace`. Say in the issue
why each golden file changed.

## Names and docs

Every crate, app and tool follows the same rules:

- The directory and the package name start with `tpt-civil-`. For example `crates/tpt-civil-core`
  is package `tpt-civil-core` and library `tpt_civil_core`. The helper tool is `tools/tpt-civil`.
- The binary keeps its short name (`road`, `civil-server`, `civil`), so commands do not change.
- Each one has a `README.md` (what it does, its scope and limits, how to test it, and related
  crates) and a `CHANGELOG.md` in [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format.
  A change to behaviour or to a public item adds an entry under `[Unreleased]`.
- Its `Cargo.toml` has `readme`, up to five `keywords`, and `categories` taken from the crates.io
  category list.

## Checklist: adding an app

Use an existing app as a model: [apps/tpt-civil-tunnel](apps/tpt-civil-tunnel) if the design runs along a chainage
(it uses the shared linear geometry), or [apps/tpt-civil-port](apps/tpt-civil-port) if it does not.

- [ ] Create `apps/tpt-civil-<name>/` with `Cargo.toml` (`[lib]` and `[[bin]]`, workspace version and
      edition, `readme`, `keywords` and `categories`), following the pattern of an existing app.
- [ ] Write `README.md` and `CHANGELOG.md` for the app (see Names and docs above).
- [ ] Add `"apps/tpt-civil-<name>"` to `members` in the root [Cargo.toml](Cargo.toml).
- [ ] Write the model in `src/lib.rs`: inputs with range checks, derived quantities, BOQ, a
      `CAVEAT` text and a "not checked" list. Keep the caveat wording consistent with the others.
- [ ] Parse the command line with `tpt-civil-cli` (`main_with`, `Common`). Do not write a new argument
      parser. The app must accept `--format`, `--out`, `--standards`, `--input`, `--as-of` and
      `--explain`.
- [ ] Add a standards file at `apps/tpt-civil-<name>/data/reference-nz.toml` and
      `apps/tpt-civil-<name>/data/generic-si.toml`. Every value has `value`, `unit`, `source`, `clause` and
      `date_checked`.
- [ ] Add `apps/tpt-civil-<name>/data/input-template.toml`. It must reproduce the reference model exactly;
      a test checks this.
- [ ] Register the app in [tools/tpt-civil/src/main.rs](tools/tpt-civil/src/main.rs) (`APPS` array, which
      feeds `civil apps`, `civil new` and `profile check`). Update the `APPS` count there.
- [ ] Add the app to the loop in `.github/workflows/ci.yml` (the "Region profiles" step), so both
      profiles are checked on every run.
- [ ] Add golden tests: the reference output, and at least one test per input that is rejected.
- [ ] Add an input file and its reports under `examples/<name>/` and `examples/output/`, generated
      with `--as-of 2026-12-23`, and index them in [examples/README.md](examples/README.md).
- [ ] Add the app to the table in [README.md](README.md) (inputs, layout) and to the layout in
      `spec.txt` section 4.1.
- [ ] Stamp the design basis and offer `--format pdf`, as the other apps do (copy the `design_basis`,
      `text_with_basis`, `json_with_basis` and `text_report_pdf` lines in `apps/tpt-civil-road/src/main.rs`).
- [ ] Add the app's input file to `EXAMPLES` in `crates/tpt-civil-server/src/lib.rs`, so the page can
      start from it. The server test runs every example through the report route.
- [ ] Add the app's entries to its `CHANGELOG.md` under `[Unreleased]`, and to the root `CHANGELOG.md`.
- [ ] Check the WebAssembly build still compiles: `cargo build -p tpt-civil-wasm --target wasm32-unknown-unknown`.

## Checklist: adding a region

A region is a standards profile, not code. See [docs/regions.md](docs/regions.md) for the full
rules. Do not change any code for a new region.

- [ ] Start from the generic profile:
      `civil init-region --region CODE --currency ISO --tax-label "TEXT" --app APP --out FILE`.
      `--tax-label` is required, because it is printed on every BOQ.
- [ ] Replace every value with a number from a dated source. Fill in `source`, `clause` and
      `date_checked` for each one. Use `project assumption` in `source` only when no document
      applies, and say so in `clause`.
- [ ] Run `civil profile check FILE --app APP --as-of YYYY-MM-DD`. It must pass with no errors and
      no warnings you cannot explain.
- [ ] Run the app with `--standards FILE` and read the report, including the "not checked" list and
      the warnings.
- [ ] Add the profile to `apps/tpt-civil-<app>/data/` and to the CI loop, if it is bundled. Bundled profiles
      are checked on every run.
- [ ] Record the source documents in the issue, so they can be checked.

## Issue notes

- One topic per issue where possible. A new app or region is one issue.
- Say which outputs changed and why. A changed golden file needs an explanation.
- Do not add a dependency without checking its licence against `deny.toml` (`cargo deny check`).
