# tpt-civil

Rust workspace of parametric civil asset designers sharing one core. Designed to run anywhere:
places, currencies and design values come from a standards profile, not from the code.

Status: concept-level models for retaining walls, roads, bridges, stormwater, water supply,
culverts/weirs/dams, tunnels, airfield pavements and wharves. Not for construction use. Every
output is concept-level, lists what was not checked, and is only as good as the profile it uses.
[docs/glossary.md](docs/glossary.md) explains the terms and what the tool is not.

## Quick start

You need Rust (the exact version is pinned in `rust-toolchain.toml`; `rustup` installs it). The
[justfile](justfile) lists the common tasks if you install `just`.

    cargo run -p tpt-civil-retaining-wall -- --type cantilever --height 3 --length 30
    cargo run -p tpt-civil-retaining-wall -- --input examples/retaining-wall/tall-cantilever.toml --as-of 2026-12-23
    cargo run -p tpt-civil-road -- --format csv

The first command prints a text report: inputs, derived quantities, an indicative bill of
quantities, and a "Not checked" list. [examples/](examples/) has input files, scenario packs and the
reports they produce.

New to the tool? Start with the [tutorials](docs/tutorials/):
[a retaining wall for a real site](docs/tutorials/01-retaining-wall-for-a-real-site.md),
[a rural road and a culvert](docs/tutorials/02-rural-road-and-culvert.md), and
[from an input file to a PDF, with a diff](docs/tutorials/03-input-to-pdf-and-diff.md). The
[cookbook](docs/cookbook.md) has short recipes for the rest.

## Inputs

| App | Input file | Flags on top of the file |
|---|---|---|
| retaining-wall | `--input FILE` | every input (`--type`, `--height`, ...) |
| bridge | `--input FILE` | every input (`--type`, `--spans`, `--width`, ...) |
| tunnel | `--input FILE` | `--ground FILE` or `--survey FILE` for the site line (samples in `examples/site/`) |
| road, drainage, water-supply, dam-culvert, port, airfield | `--input FILE` | none |

Each app's input file is TOML. Missing keys take the reference values, unknown keys are an
error (with a "did you mean" hint when a key is close), and a list in the file (nodes, PVIs,
surfaces, ...) replaces the reference list. Start from the template: `civil new APP --out
my-project.toml`. Each template reproduces the reference model exactly (a test checks this), so
editing one value at a time is safe.

## Common options

Every app's command-line tool accepts:

- `--format text|json|csv|pdf` (`dxf` and `xlsx` are also available for the retaining wall; `pdf`,
  `dxf` and `xlsx` need `--out`)
- `--out FILE` to write to a file instead of stdout
- `--standards FILE` to price and check against a region profile (default: the generic placeholder profile, `generic-si.toml`)
- `--as-of YYYY-MM-DD` the report date. Fix it for reproducible output; default is today (UTC)
- `--explain` lists the standards values the run used, with their sources and review dates, on stderr
- `-h`, `--help`

Every text and JSON report ends with its **design basis**: a SHA-256 over the app, the tool version,
the report date, the flags, the input file and the standards in use. Two reports with the same
basis came from the same inputs. The PDF carries it too.

Values outside the documented ranges are rejected with an error that names the field, not clamped.

## The `civil` helper

    cargo run -p tpt-civil -- profile check my-region.toml --app road --as-of 2026-12-23
    cargo run -p tpt-civil -- profile status my-region.toml --app road --due-within 60
    cargo run -p tpt-civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml
    cargo run -p tpt-civil -- new retaining-wall --out my-wall.toml
    cargo run -p tpt-civil -- run road --format json

- `profile check` lists missing values, missing sources and placeholders. A review date more than
  12 months old is an error; no review date is a warning. `--strict` fails on warnings too.
- `profile status` lists each value's state (reviewed, due soon, over 12 months, not reviewed,
  placeholder), its review date, its owner and its source. `--due-within DAYS` exits 1 when a value
  is due in that time.
- `init-region` writes a region profile from the generic one, with an owner field on every value, and
  lists the values still to fill in.
- `new APP` writes a commented starter input file for an app.
- `run APP` runs an app's binary, so you need only this command.
- `sweep` varies one input (or two, as a grid) over a range, runs the app for each value, and lists
  the Pareto set over the objectives you name.
- `tornado` runs each input at its low and high value and ranks the inputs by how far the
  objective moves.
- `corridor FILE` runs several apps as one stretch (road, bridge, culvert), totals their BOQs and
  checks the declared chainage for overlaps. See [examples/corridor/](examples/corridor/).
- `project wrap|check|run` turns an input file into a project file (JSON), checks it, and runs it.
- `diff A.json B.json` lists what changed between two saved runs (any app's JSON). Exits 1 when
  anything changed.

Examples:

    cargo run -p tpt-civil -- sweep --app retaining-wall --vary height_m --from 2 --to 6 --steps 5 \
        --objective boq.total:min --objective derived.earth_thrust_kn_per_m:min --as-of 2026-12-23
    cargo run -p tpt-civil -- tornado --app retaining-wall --vary height_m:2:6 --vary length_m:20:60 \
        --objective boq.total:min --as-of 2026-12-23
    cargo run -p tpt-civil -- diff before.json after.json

`--objective` is a JSON path in the app's `--format json` output (`boq.total`). The app's binary
must be built first (`cargo build --workspace`).

## Web page and API

    cargo run -p tpt-civil-server -- --addr 127.0.0.1:8080

Then open http://127.0.0.1:8080. Pick a model, optionally start from one of its examples, edit the
inputs, and run. A field the check rejects is outlined in red. Download JSON or CSV directly, and read
the "Not checked" list beside the report. The server has no login, so keep it on `127.0.0.1` unless you
need network access.

![The web page after a run of the retaining wall starter values: the report, with the Not checked list beside it](docs/images/web-page.png)

The page builds its input form from each app's input template (`GET /api/inputs?app=ID`), so every
app takes the same keys as its input file. `GET /api/examples?app=ID` lists the examples, and
`POST /api/report` takes the same object as `inputs` (see `civil new APP` for the keys).

**No server:** the same page runs as a static site, with the model compiled to WebAssembly:

    rustup target add wasm32-unknown-unknown
    tools/build-pages.sh          # writes dist/pages/

Serve `dist/pages/` with any static file server. The Pages workflow publishes it from `master`.

## AI assistants (MCP)

`civil-mcp` is a Model Context Protocol server over stdio. It exposes five tools: `list_apps`,
`get_inputs`, `list_examples`, `run_app` and `diff_reports`. It uses the same route table as the page,
so the results match. See [crates/tpt-civil-mcp](crates/tpt-civil-mcp/README.md).

    cargo build -p tpt-civil-mcp --release

## Layout

- `crates/` shared libraries: `tpt-civil-core` (validation, Pareto), `tpt-civil-standards` (profiles with
  provenance), `tpt-civil-cli` (common command-line flags and the design basis), `tpt-civil-boq`
  (bill of quantities), `tpt-civil-output` (CSV, PDF, DXF, XLSX, golden files, JSON diff),
  `tpt-civil-linear` (alignments and profiles), `tpt-civil-network` (drainage and distribution
  networks, Hazen-Williams and Manning), `tpt-civil-pavement` (layers), `tpt-civil-project` (project
  file), `tpt-civil-gis` (site-context adapter, no network calls), `tpt-civil-server` (HTTP API and
  web page), `tpt-civil-wasm` (the same routes in WebAssembly), `tpt-civil-mcp` (MCP server).
- `apps/` one folder per asset: a library plus a command-line tool.
- `tools/tpt-civil` the `civil` helper (profile check and status, starter files, region profiles,
  sweep, tornado, corridor, project, diff).
- `examples/` input files and the reports they produce, scenario packs and a corridor example.
- `templates/client-project/` a starting folder for a project: inputs, a standards profile, a justfile that makes the reports, a sign-off page and an optional CI workflow. See its [README](templates/client-project/README.md).
- `docs/` how to use and extend the project: [tutorials](docs/tutorials/), [cookbook](docs/cookbook.md),
  [glossary](docs/glossary.md), [what this is not](docs/what-this-is-not.md), [regions](docs/regions.md), [reviewer sign-off](docs/reviewer-signoff.md),
  [good first issues](docs/good-first-issues.md), and the release and standards-update checklists.
- Every crate, app and tool has its own `README.md` and `CHANGELOG.md`. Package names start with
  `tpt-civil-`, and the binaries keep their short names, so the commands above do not change.

Each crate and app, with its README:

| Crate or app | What it is | Docs |
|---|---|---|
| tpt-civil-core | AssetModel trait, validation, Pareto front | [README](crates/tpt-civil-core/README.md) |
| tpt-civil-standards | Standards values with provenance and owners, loaded from TOML | [README](crates/tpt-civil-standards/README.md) |
| tpt-civil-cli | Shared command-line flags, exit codes, design basis | [README](crates/tpt-civil-cli/README.md) |
| tpt-civil-boq | Indicative bill of quantities | [README](crates/tpt-civil-boq/README.md) |
| tpt-civil-output | CSV, XLSX, PDF and DXF writers; golden files; JSON diff | [README](crates/tpt-civil-output/README.md) |
| tpt-civil-linear | Alignment, vertical profile, sections, earthworks | [README](crates/tpt-civil-linear/README.md) |
| tpt-civil-network | Pipe networks, Manning and Hazen-Williams | [README](crates/tpt-civil-network/README.md) |
| tpt-civil-pavement | Shared pavement layers | [README](crates/tpt-civil-pavement/README.md) |
| tpt-civil-project | Versioned project file | [README](crates/tpt-civil-project/README.md) |
| tpt-civil-gis | Survey and chainage file adapter | [README](crates/tpt-civil-gis/README.md) |
| tpt-civil-server | HTTP API and web page (binary `civil-server`) | [README](crates/tpt-civil-server/README.md) |
| tpt-civil-wasm | Report routes in WebAssembly, for the static page | [README](crates/tpt-civil-wasm/README.md) |
| tpt-civil-mcp | Model Context Protocol server (binary `civil-mcp`) | [README](crates/tpt-civil-mcp/README.md) |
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

## Testing

    cargo test --workspace
    cargo clippy --workspace --all-targets -- -D warnings
    cargo fmt --all -- --check

Golden outputs are regenerated only with `TPT_UPDATE_GOLDEN=1` (see `docs/standards-update.md`).
`tools/regenerate-examples.sh` rebuilds the reports in `examples/output/`. A pre-commit hook that runs
the format and lint checks is in `tools/pre-commit`.

## Contributing

Contributions are by issue only; pull requests are not accepted. See
[CONTRIBUTING.md](CONTRIBUTING.md), the [issue templates](.github/ISSUE_TEMPLATE/), and
[good first issues](docs/good-first-issues.md).

## Policy

`rust-toolchain.toml` pins the toolchain. `deny.toml` holds the licence and source policy (see
spec.txt 2.2). Run `cargo deny check` and `cargo audit`.

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright TPT Solutions.

## Planning

`spec.txt` (design), `TODO.md` (phased plan, with the open items) and `CHANGELOG.md` (the project's
changes).
