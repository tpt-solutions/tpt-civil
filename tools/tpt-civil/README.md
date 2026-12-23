# tpt-civil

The `civil` helper tool. It checks region profiles, starts input files and region profiles,
runs parameter sweeps, and compares saved reports. It does not contain asset logic: it runs
the apps' own code and reads their bundled profiles and templates.

The package is `tpt-civil`. The binary is named `civil`.

## Commands

    cargo run -p tpt-civil -- apps
    cargo run -p tpt-civil -- profile check my-region.toml --app road --as-of 2026-12-23
    cargo run -p tpt-civil -- new retaining-wall --out my-wall.toml
    cargo run -p tpt-civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml
    cargo run -p tpt-civil -- sweep --app retaining-wall --vary height_m --from 2 --to 6 --steps 5 \
        --objective boq.total:min --objective derived.earth_thrust_kn_per_m:min --as-of 2026-12-23
    cargo run -p tpt-civil -- diff before.json after.json

- **`apps`** lists the nine apps.
- **`profile check`** lists missing values, missing sources and placeholders in a region profile.
  A review date more than 12 months old is an error. No review date is a warning. Add `--strict`
  to fail on warnings too.
- **`new APP`** writes a commented starter input file for an app. Each template reproduces the
  reference model exactly, so editing one value at a time is safe.
- **`init-region`** writes a region profile from the generic one, with `[meta]` set.
  `--tax-label` is required, because it is printed on every bill of quantities.
- **`sweep`** varies one scalar input over an evenly spaced range, runs the app for each value,
  and lists the Pareto set over the objectives you name. `--vary` is a dotted TOML key.
  `--objective` is a JSON path in the app's `--format json` output, with `min` or `max`. Failed
  runs are listed and left out of the set. Build the app first (`cargo build -p tpt-civil-road`).
  The sweep runs the app's binary, which must sit next to `civil`.
- **`diff`** compares two saved runs (any app, `--format json`). It lists each changed, added and
  removed value with its path, and exits with status 1 when anything changed.

Each app's shipped profiles are read at build time (`APPS`), so the tool needs no app code to
check them. CI runs `profile check` on every bundled profile of every app.

## Using it

Run it from the workspace with `cargo run -p tpt-civil --`, or build it once with
`cargo build -p tpt-civil` and run `target/debug/civil`.

## Testing

    cargo test -p tpt-civil

## Related crates

- [tpt-civil-cli](../../crates/tpt-civil-cli) for the shared command line flags.
- [tpt-civil-standards](../../crates/tpt-civil-standards) for profile loading.
- [docs/regions.md](../../docs/regions.md) and [docs/standards-update.md](../../docs/standards-update.md)
  explain the profile rules.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this tool.
