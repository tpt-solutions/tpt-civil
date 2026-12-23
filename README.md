# tpt-civil

Rust workspace of parametric civil asset designers sharing one core. Designed to run anywhere:
places, currencies and design values come from a standards profile, not from the code.

Status: concept-level models for retaining walls, roads, bridges, stormwater, water supply,
culverts/weirs/dams, tunnels, airfield pavements and wharves. Not for construction use. Every
output is concept-level, lists what was not checked, and is only as good as the profile it uses.

## Quick start

You need Rust (the exact version is pinned in `rust-toolchain.toml`; `rustup` installs it).

    cargo run -p retaining-wall -- --type cantilever --height 3 --length 30
    cargo run -p retaining-wall -- --input examples/retaining-wall/tall-cantilever.toml --as-of 2026-12-23
    cargo run -p road -- --format csv

The first command prints a text report: inputs, derived quantities, an indicative bill of
quantities, and a "Not checked" list. [examples/](examples/) has input files and the reports they
produce.

## Inputs

| App | Input file | Flags on top of the file |
|---|---|---|
| retaining-wall | `--input FILE` | every input (`--type`, `--height`, ...) |
| bridge | `--input FILE` | every input (`--type`, `--spans`, `--width`, ...) |
| tunnel | `--input FILE` | `--ground FILE` or `--survey FILE` for the site line |
| road, drainage, water-supply, dam-culvert, port, airfield | `--input FILE` | none |

Each app's input file is TOML. Missing keys take the reference values, unknown keys are an
error, and a list in the file (nodes, PVIs, surfaces, ...) replaces the reference list. Start from
the template: `civil new APP --out my-project.toml`. Each template reproduces the reference model
exactly (a test checks this), so editing one value at a time is safe.

## Common options

Every app's command-line tool accepts:

- `--format text|json|csv` (`pdf`, `dxf` and `xlsx` are also available for the retaining wall, with `--out`)
- `--out FILE` to write to a file instead of stdout
- `--standards FILE` to price and check against a region profile (default: the reference profile)
- `--as-of YYYY-MM-DD` the report date. Fix it for reproducible output; default is today (UTC)
- `--explain` lists the standards values the run used, with their sources and review dates, on stderr
- `-h`, `--help`

Values outside the documented ranges are rejected with an error that names the field, not clamped.

## Helper tool

    cargo run -p civil -- profile check my-region.toml --app road --as-of 2026-12-23
    cargo run -p civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml
    cargo run -p civil -- new retaining-wall --out my-wall.toml

- `profile check` lists missing values, missing sources and placeholders. A review date more than
  12 months old is an error; no review date is a warning. Add `--strict` to fail on warnings too.
- `init-region` writes a region profile from the generic one, with `[meta]` set.
- `new APP` writes a commented starter input file for an app.

Compare two saved runs (any app, `--format json`):

    cargo run -p civil -- diff before.json after.json

It lists each changed, added and removed value with its path. It exits 1 when anything changed.

## Web page and API

    cargo run -p civil-server -- --addr 127.0.0.1:8080

Then open http://127.0.0.1:8080. The server has no login, so keep it on `127.0.0.1` unless you
need network access. Only the retaining wall takes inputs from the page; the other apps run their
reference model.

## Layout

- `crates/` shared libraries: `civil-core` (validation, Pareto), `civil-standards` (profiles with
  provenance), `civil-cli` (common command-line flags), `civil-boq` (bill of quantities),
  `civil-output` (CSV, PDF, DXF, XLSX, golden files), `civil-linear` (alignments and profiles),
  `civil-network` (drainage and distribution networks, Hazen-Williams and Manning),
  `civil-pavement` (layers), `civil-project` (project file), `civil-gis` (site-context adapter, no
  network calls), `civil-server` (HTTP API and web page).
- `apps/` one folder per asset: a library plus a command-line tool.
- `tools/civil` the `civil` helper (profile check, starter files, region profiles).
- `examples/` input files and the reports they produce, generated with `--as-of 2026-12-23`.
- `docs/` how to use and extend the project (`regions.md`, `standards-update.md`,
  `release-checklist.md`).

## Testing

    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings
    cargo fmt --all -- --check

Golden outputs are regenerated only with `TPT_UPDATE_GOLDEN=1` (see `docs/standards-update.md`).

## Policy

`rust-toolchain.toml` pins the toolchain. `deny.toml` holds the licence and source policy (see
spec.txt 2.2). Run `cargo deny check` and `cargo audit`.

No licence file has been added yet. This is an owner decision (see TODO.md).

## Planning

`spec.txt` (design) and `TODO.md` (phased plan, with the open items).
