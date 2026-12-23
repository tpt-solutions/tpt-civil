# Cookbook

Short recipes. Each one runs from the repository root, with the binaries built (`cargo build
--workspace`, or `just build`). Use `--as-of 2026-12-23` (or any fixed date) when you want a
report that does not change from day to day.

## Start an input file

    cargo run -q -p tpt-civil -- new road --out my-road.toml

Edit the keys you need. Keys you leave out take the reference values. Run it:

    cargo run -q -p tpt-civil-road -- --input my-road.toml --as-of 2026-12-23

## Run any app through `civil`

    cargo run -q -p tpt-civil -- run road --format json

`civil run APP` is the app's own binary with the same arguments.

## Check a region profile

    cargo run -q -p tpt-civil -- profile check my-region.toml --app road --as-of 2026-12-23

Errors (missing values, no source, a review date over 12 months old) fail with exit 1. Add
`--strict` to fail on warnings too.

## See which values are reviewed, and who owns them

    cargo run -q -p tpt-civil -- profile status my-region.toml --app road

Each value shows its state (reviewed, due soon, over 12 months, not reviewed, placeholder), its
review date, its owner and its source.

To warn before a review lapses, give the days ahead to look. The command exits 1 if any value is
due in that time or already over:

    cargo run -q -p tpt-civil -- profile status my-region.toml --due-within 60

## Start a region

    cargo run -q -p tpt-civil -- init-region --region AU --currency AUD --tax-label "ex GST" --app road --out au-road.toml

It writes the generic profile with an `owner` field on every value, and lists the values still to
fill in. Fill in each value from a dated source, set its owner, then run `profile status` and
`profile check`. See [regions.md](regions.md).

## Sweep one input

    cargo run -q -p tpt-civil -- sweep --app retaining-wall --vary height_m --from 2 --to 6 --steps 5 \
        --objective boq.total:min --objective derived.earth_thrust_kn_per_m:min --as-of 2026-12-23

The rows are the values; `*` marks the Pareto set (the runs no other run beats on every objective).
The app's binary must be built first.

## Sweep two inputs (a grid)

    cargo run -q -p tpt-civil -- sweep --app retaining-wall \
        --vary height_m --from 2 --to 6 --steps 3 \
        --vary2 length_m --from2 20 --to2 60 --steps2 3 \
        --objective boq.total:min --as-of 2026-12-23

Every height is run at every length: nine runs. `--format json` gives them as data.

## Rank the inputs by how much they matter (tornado)

    cargo run -q -p tpt-civil -- tornado --app retaining-wall \
        --vary height_m:2:6 --vary length_m:20:60 --vary surcharge_kpa:5:20 \
        --objective boq.total:min --as-of 2026-12-23

Each input is run at its low and high value, with the rest at the base. The widest swing is the
input that moves the answer most.

## Compare two runs

    cargo run -q -p tpt-civil-road -- --format json --as-of 2026-12-23 --out before.json
    cargo run -q -p tpt-civil-road -- --input my-road.toml --format json --as-of 2026-12-23 --out after.json
    cargo run -q -p tpt-civil -- diff before.json after.json

`diff` lists each changed, added and removed value, and exits 1 when anything changed. It works on
any app's JSON.

## Save and reuse a project

    cargo run -q -p tpt-civil -- project wrap my-road.toml --app road --title "Option A" --out option-a.json
    cargo run -q -p tpt-civil -- project check option-a.json
    cargo run -q -p tpt-civil -- project run option-a.json --format text --as-of 2026-12-23

A project file is JSON: the app, a title, and the inputs. `project run` writes the inputs to a
temporary TOML file and runs the app.

## Run a corridor

A corridor file lists components, each with its app, its input file and its chainage. See
`examples/corridor/option-a.toml`.

    cargo run -q -p tpt-civil -- corridor examples/corridor/option-a.toml --as-of 2026-12-23

The output has one row per component, the chainage overlaps (a note, not an error: a bridge
legitimately sits on a road), and the total BOQ when all components use one currency. Each input
must agree with the chainage in the corridor file. The apps do not read the chainage back.

## Make a PDF

Every app takes `--format pdf`; the file goes to `--out`:

    cargo run -q -p tpt-civil-road -- --as-of 2026-12-23 --format pdf --out road.pdf

The PDF carries the same text as the text report, including the "Not checked" list and the design
basis.

## Check that a report is the one you think it is

Every text and JSON report ends with its design basis. Two reports with the same basis came from the
same inputs, standards, report date and tool version:

    grep "Design basis" road.txt

## Regenerate the examples

    tools/regenerate-examples.sh

CI runs this on every change and comments the diff on the pull request. Commit the new files only
when the change is intended.

## Use it from an AI assistant

Build `civil-mcp` and register it (see [the MCP README](../crates/tpt-civil-mcp/README.md)). The
assistant can then list the apps, read the inputs, run a model, and diff two reports, with the same
results as the command line.

## Use the web page

    cargo run -p tpt-civil-server -- --addr 127.0.0.1:8080

Open http://127.0.0.1:8080. Pick a model, then "Start from" an example to load its inputs. A field
the check rejects is outlined in red. "Download JSON" and "Download CSV" fetch the report in those
formats. The "Not checked" panel sits beside the text report.

The same page runs with no server: build the WebAssembly module and the Pages bundle
(`just pages`), then open `dist/` with any static file server.
