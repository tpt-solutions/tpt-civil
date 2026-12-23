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

| App | Inputs | How |
|---|---|---|
| retaining-wall | yes | flags, or `--input FILE` (TOML; see `civil new retaining-wall`) |
| bridge | yes | flags (`--type`, `--spans`, `--width`, ...) |
| tunnel | partly | `--ground FILE` or `--survey FILE` for the site line |
| road, drainage, water-supply, dam-culvert, port, airfield | no | run the reference model only |

Only the retaining wall reads `--input` files so far. The other apps are the next step (TODO.md).

## Common options

Every app's command-line tool accepts:

- `--format text|json|csv` (`pdf`, `dxf` and `xlsx` are also available for the retaining wall, with `--out`)
- `--out FILE` to write to a file instead of stdout
- `--standards FILE` to price and check against a region profile (default: the reference profile)
- `--as-of YYYY-MM-DD` the report date. Fix it for reproducible output; default is today (UTC)
- `-h`, `--help`

Values outside the documented ranges are rejected with an error that names the field, not clamped.

## Helper tool

    cargo run -p civil -- profile check my-region.toml --app road --as-of 2026-12-23
    cargo run -p civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml
    cargo run -p civil -- new retaining-wall --out my-wall.toml

- `profile check` lists missing values, missing sources, placeholders and reviews older than 12
  months. Add `--strict` to fail on warnings as well (useful in CI).
- `init-region` writes a region profile from the generic one, with `[meta]` set.
- `new retaining-wall` writes a commented starter input file.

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
