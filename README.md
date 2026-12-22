# tpt-civil

Rust workspace of parametric civil asset designers sharing one core. Designed to run anywhere:
places, currencies and design values come from a standards profile, not from the code.

Status: concept-level models for retaining walls, roads, bridges, stormwater, water supply,
culverts/weirs/dams, tunnels, airfield pavements and wharves. Not for construction use. Every
output is concept-level, lists what was not checked, and is only as good as the profile it uses.

## Layout

- `crates/` shared libraries: `civil-core` (validation, Pareto), `civil-standards` (profiles with
  provenance), `civil-boq` (bill of quantities), `civil-output` (CSV, PDF, DXF, XLSX, golden
  files), `civil-linear` (alignments and profiles), `civil-network` (drainage and distribution
  networks, Hazen-Williams and Manning), `civil-pavement` (layers), `civil-project` (project file).
- `apps/` one folder per asset: a library plus a command-line tool.
- `docs/` how to use and extend the project (`regions.md`, `standards-update.md`).

## Run

    cargo test --workspace
    cargo run -p retaining-wall -- --type cantilever --height 3 --length 30 --format text
    cargo run -p road -- --format json --standards my-region.toml

Every app's command-line tool accepts `--format text|json|csv` and `--out FILE`, and
`--standards FILE` to price and check against a region profile. Without it, the bundled reference
profile (New Zealand placeholder values) is used. See [docs/regions.md](docs/regions.md).

## Policy

`rust-toolchain.toml` pins the toolchain. `deny.toml` holds the licence and source policy (see
spec.txt 2.2). Run `cargo deny check` and `cargo audit`.

## Planning

`spec.txt` (design) and `TODO.md` (phased plan).
