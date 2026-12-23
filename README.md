# tpt-civil

Rust workspace of parametric civil asset designers sharing one core. Designed to run anywhere:
places, currencies and design values come from a standards profile, not from the code.

Status: concept-level models for retaining walls, roads, bridges, stormwater, water supply,
culverts/weirs/dams, tunnels, airfield pavements and wharves. Not for construction use. Every
output is concept-level, lists what was not checked, and is only as good as the profile it uses.

## Quick start

You need Rust (the exact version is pinned in `rust-toolchain.toml`; `rustup` installs it).

    cargo run -p tpt-civil-retaining-wall -- --type cantilever --height 3 --length 30
    cargo run -p tpt-civil-retaining-wall -- --input examples/retaining-wall/tall-cantilever.toml --as-of 2026-12-23
    cargo run -p tpt-civil-road -- --format csv

The first command prints a text report: inputs, derived quantities, an indicative bill of
quantities, and a "Not checked" list. [examples/](examples/) has input files and the reports they
produce.

## Inputs

| App | Input file | Flags on top of the file |
|---|---|---|
| retaining-wall | `--input FILE` | every input (`--type`, `--height`, ...) |
| bridge | `--input FILE` | every input (`--type`, `--spans`, `--width`, ...) |
| tunnel | `--input FILE` | `--ground FILE` or `--survey FILE` for the site line (samples in `examples/site/`) |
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

    cargo run -p tpt-civil -- profile check my-region.toml --app road --as-of 2026-12-23
    cargo run -p tpt-civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml
    cargo run -p tpt-civil -- new retaining-wall --out my-wall.toml

- `profile check` lists missing values, missing sources and placeholders. A review date more than
  12 months old is an error; no review date is a warning. Add `--strict` to fail on warnings too.
- `init-region` writes a region profile from the generic one, with `[meta]` set.
- `new APP` writes a commented starter input file for an app.
- `sweep` varies one input over a range, runs the app for each value, and lists the Pareto set over
  the objectives you name. Build the app first (`cargo build -p tpt-civil-road`).

    cargo run -p tpt-civil -- sweep --app retaining-wall --vary height_m --from 2 --to 6 --steps 5 \
        --objective boq.total:min --objective derived.earth_thrust_kn_per_m:min --as-of 2026-12-23

  `--vary` is a dotted TOML key; `--objective` is a JSON path in the app's `--format json` output
  with `min` or `max`. Failed runs (for example a value out of range) are listed and left out of
  the set. Add `--format json` for the runs as data.

Compare two saved runs (any app, `--format json`):

    cargo run -p tpt-civil -- diff before.json after.json

It lists each changed, added and removed value with its path. It exits 1 when anything changed.

## Web page and API

    cargo run -p tpt-civil-server -- --addr 127.0.0.1:8080

Then open http://127.0.0.1:8080. The server has no login, so keep it on `127.0.0.1` unless you
need network access.

The page builds its input form from each app's input template (`GET /api/inputs?app=ID`), so every
app takes the same keys as its input file. `POST /api/report` takes the same object as `inputs`
(see `civil new APP` for the keys). Values go through the app's own parser and range checks.

## Layout

- `crates/` shared libraries: `tpt-civil-core` (validation, Pareto), `tpt-civil-standards` (profiles with
  provenance), `tpt-civil-cli` (common command-line flags), `tpt-civil-boq` (bill of quantities),
  `tpt-civil-output` (CSV, PDF, DXF, XLSX, golden files), `tpt-civil-linear` (alignments and profiles),
  `tpt-civil-network` (drainage and distribution networks, Hazen-Williams and Manning),
  `tpt-civil-pavement` (layers), `tpt-civil-project` (project file), `tpt-civil-gis` (site-context adapter, no
  network calls), `tpt-civil-server` (HTTP API and web page).
- `apps/` one folder per asset: a library plus a command-line tool.
- Every crate, app and tool has its own `README.md` and `CHANGELOG.md`. Package names start with
  `tpt-civil-`, and the binaries keep their short names, so the commands above do not change.

## Crate index

| Crate or app | What it is | Docs |
|---|---|---|
| tpt-civil-core | AssetModel trait, validation, Pareto front | [README](crates/tpt-civil-core/README.md) |
| tpt-civil-standards | Standards values with provenance, loaded from TOML | [README](crates/tpt-civil-standards/README.md) |
| tpt-civil-cli | Shared command-line flags and exit codes | [README](crates/tpt-civil-cli/README.md) |
| tpt-civil-boq | Indicative bill of quantities | [README](crates/tpt-civil-boq/README.md) |
| tpt-civil-output | CSV, XLSX, PDF and DXF writers; golden files | [README](crates/tpt-civil-output/README.md) |
| tpt-civil-linear | Alignment, vertical profile, sections, earthworks | [README](crates/tpt-civil-linear/README.md) |
| tpt-civil-network | Pipe networks, Manning and Hazen-Williams | [README](crates/tpt-civil-network/README.md) |
| tpt-civil-pavement | Shared pavement layers | [README](crates/tpt-civil-pavement/README.md) |
| tpt-civil-project | Versioned project file | [README](crates/tpt-civil-project/README.md) |
| tpt-civil-gis | Survey and chainage file adapter | [README](crates/tpt-civil-gis/README.md) |
| tpt-civil-server | HTTP API and web page (binary `civil-server`) | [README](crates/tpt-civil-server/README.md) |
| tpt-civil-retaining-wall | Retaining wall (binary `retaining-wall`) | [README](apps/tpt-civil-retaining-wall/README.md) |
| tpt-civil-road | Rural road (binary `road`) | [README](apps/tpt-civil-road/README.md) |
| tpt-civil-bridge | Road bridge (binary `bridge`) | [README](apps/tpt-civil-bridge/README.md) |
| tpt-civil-drainage | Stormwater (binary `drainage`) | [README](apps/tpt-civil-drainage/README.md) |
| tpt-civil-water-supply | Water supply (binary `water-supply`) | [README](apps/tpt-civil-water-supply/README.md) |
| tpt-civil-dam-culvert | Culvert, weir and small dam (binary `dam-culvert`) | [README](apps/tpt-civil-dam-culvert/README.md) |
| tpt-civil-tunnel | Tunnel (binary `tunnel`) | [README](apps/tpt-civil-tunnel/README.md) |
| tpt-civil-airfield | Airfield pavement (binary `airfield`) | [README](apps/tpt-civil-airfield/README.md) |
| tpt-civil-port | Wharf (binary `port`) | [README](apps/tpt-civil-port/README.md) |
| tpt-civil | Helper tool (binary `civil`) | [README](tools/tpt-civil/README.md) |
- `tools/tpt-civil` the `civil` helper (profile check, starter files, region profiles).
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
