# tpt-civil

The `civil` helper tool. It checks and reports on region profiles, starts input files and region
profiles, runs an app, runs parameter sweeps and tornado charts, totals corridors, manages project
files, and compares saved reports. It does not contain asset logic: it runs the apps' own binaries
and reads their bundled profiles and templates.

The package is `tpt-civil`. The binary is named `civil`.

## Commands

    cargo run -p tpt-civil -- apps
    cargo run -p tpt-civil -- profile check my-region.toml --app road --as-of 2026-12-23
    cargo run -p tpt-civil -- profile status my-region.toml --app road --due-within 60
    cargo run -p tpt-civil -- new retaining-wall --out my-wall.toml
    cargo run -p tpt-civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml
    cargo run -p tpt-civil -- run road --format json
    cargo run -p tpt-civil -- sweep --app retaining-wall --vary height_m --from 2 --to 6 --steps 5 \
        --objective boq.total:min --as-of 2026-12-23
    cargo run -p tpt-civil -- tornado --app retaining-wall --vary height_m:2:6 --vary length_m:20:60 \
        --objective boq.total:min --as-of 2026-12-23
    cargo run -p tpt-civil -- corridor examples/corridor/option-a.toml --as-of 2026-12-23
    cargo run -p tpt-civil -- project wrap my-wall.toml --app retaining-wall --title "Option A" --out a.json
    cargo run -p tpt-civil -- diff before.json after.json

- **`apps`** lists the nine apps.
- **`profile check`** lists missing values, missing sources and placeholders in a region profile.
  A review date more than 12 months old is an error. No review date is a warning. Add `--strict`
  to fail on warnings too.
- **`profile status`** lists each value with its state (`reviewed`, `due soon`, `over 12 months`,
  `not reviewed`, `placeholder`), its review date, its owner and its source. It always exits 0
  unless `--due-within DAYS` is given: then it exits 1 when a value reaches its 12-month limit within
  those days, or is already past it. The weekly `review-dates` workflow uses this.
- **`new APP`** writes a commented starter input file for an app. Each template reproduces the
  reference model exactly, so editing one value at a time is safe.
- **`init-region`** writes a region profile from the generic one, with `[meta]` set and an `owner`
  field on every value. `--tax-label` is required, because it is printed on every bill of quantities.
  It then lists the values still to fill in.
- **`run APP`** runs the app's binary with the same arguments. The app must be built first
  (`cargo build --workspace`).
- **`sweep`** varies one scalar input over an evenly spaced range, runs the app for each value, and
  lists the Pareto set over the objectives you name. Add `--vary2 KEY --from2 A --to2 B --steps2 N`
  to run every value of the first input at every value of a second: a grid. `--vary` is a dotted TOML
  key. `--objective` is a JSON path in the app's `--format json` output, with `min` or `max`. Failed
  runs are listed and left out of the set.
- **`tornado`** runs each `--vary KEY:LOW:HIGH` at its low and high value, with the rest at the base,
  and ranks the inputs by how far the one objective moves. Failed runs have no swing.
- **`corridor FILE`** runs several apps as one stretch. The file lists components, each with an app,
  an input file (relative to the corridor file) and a declared chainage (`start_m`, `end_m`). The
  output totals the components' BOQs (only when they share one currency), and lists chainage
  overlaps as notes. A component's `total_path` defaults to `boq.total`; use it for an app whose
  total is nested (the tunnel's is `design.boq.total`). A component can set `length_path` to the
  length the app reports (road `derived.length_m`, bridge `span.total_length_m`); the run then fails
  if that differs from `end_m - start_m` by more than 0.5 m. Without it, the chainage is not checked
  against the input. For a culvert, `total_path = "boq.by_asset.culvert"` costs the culvert alone.
- **`project wrap|check|run`** turns a TOML input into a project file (JSON, from `tpt-civil-project`),
  checks the envelope, and runs the project's app on its inputs. Arguments after the file go to the app.
- **`diff`** compares two saved runs (any app, `--format json`). It lists each changed, added and
  removed value with its path, and exits with status 1 when anything changed.

Each app's shipped profiles are read at build time (`APPS`), so the tool needs no app code to
check them. CI runs `profile check` on every bundled profile of every app.

## Using it

Run it from the workspace with `cargo run -p tpt-civil --`, or build it once with
`cargo build -p tpt-civil` and run `target/debug/civil`. The sweep, tornado, corridor and `run`
commands run the apps' binaries, which `cargo build --workspace` puts next to `civil`.

## Testing

    cargo test -p tpt-civil

## Related crates

- [tpt-civil-cli](../../crates/tpt-civil-cli) for the shared command line flags and the design basis.
- [tpt-civil-standards](../../crates/tpt-civil-standards) for profile loading and owners.
- [tpt-civil-output](../../crates/tpt-civil-output) for the JSON diff.
- [tpt-civil-project](../../crates/tpt-civil-project) for the project file format.
- [docs/cookbook.md](../../docs/cookbook.md) has a recipe for each command.
- [docs/regions.md](../../docs/regions.md) and [docs/standards-update.md](../../docs/standards-update.md)
  explain the profile rules.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this tool.
