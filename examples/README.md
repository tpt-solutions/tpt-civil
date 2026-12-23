# Examples

Input files and the reports they produce. Every report here is generated with `--as-of
2026-12-23`, so regenerating it gives the same file. The `output/` folder holds the reports.

Each app's input file is TOML. Missing keys take the reference values. To start your own, run
`civil new APP --out my-project.toml`, which writes a commented template.

## Retaining wall

| Input | What it shows | Report |
|---|---|---|
| `retaining-wall/tall-cantilever.toml` | 4.5 m cantilever, 60 m long | `retaining-wall-tall-cantilever.txt` and `.json` |
| `retaining-wall/short-gravity.toml` | 2 m gravity wall, low surcharge | `retaining-wall-short-gravity.txt` |
| `retaining-wall/sloping-groundwater.toml` | sloping backfill, water table, batter | `retaining-wall-sloping-groundwater.txt` |

    cargo run -p retaining-wall -- --input examples/retaining-wall/sloping-groundwater.toml --as-of 2026-12-23

Flags override the file, so this makes the wall 5 m tall:

    cargo run -p retaining-wall -- --input examples/retaining-wall/tall-cantilever.toml --height 5

## Other apps: one change from the reference

Each input changes one thing from the reference model, so the difference is easy to see with
`civil diff`.

| Input | Change | Report |
|---|---|---|
| `road/thicker-pavement.toml` | asphalt 150 mm, earthworks every 10 m | `road-thicker-pavement.txt` |
| `tunnel/circular-bore.toml` | circular 8 m bore instead of the horseshoe | `tunnel-circular-bore.txt` |
| `bridge/box-girder.toml` | box girder, 40 60 40 m spans, 12 m wide | `bridge-box-girder.txt` |
| `drainage/no-detention.toml` | no detention storage at the outfall | `drainage-no-detention.txt` |
| `water-supply/higher-reservoir.toml` | reservoir 10 m higher | `water-supply-higher-reservoir.txt` |
| `dam-culvert/larger-flood.toml` | dam designed for a 200 m³/s flood | `dam-culvert-larger-flood.txt` |
| `port/deeper-berth.toml` | dredged to 10 m | `port-deeper-berth.txt` |
| `airfield/longer-runway.toml` | 2400 m runway (both surfaces listed) | `airfield-longer-runway.txt` |

Compare an example with its reference:

    cargo run -p road -- --as-of 2026-12-23 --format json --out before.json
    cargo run -p road -- --input examples/road/thicker-pavement.toml --as-of 2026-12-23 --format json --out after.json
    cargo run -p civil -- diff before.json after.json

## Reference reports

These are the reference model of each app, with no input file:
`road-reference.txt`, `drainage-reference.txt`, `water-supply-reference.txt`,
`dam-culvert-reference.txt`, `tunnel-reference.txt`, `airfield-reference.txt`, `port-reference.txt`,
`bridge-reference.txt` (the 3-span beam), and `bridge-box-40-60-40.txt` (a box girder given as
flags):

    cargo run -p bridge -- --type box --spans 40,60,40 --width 12 --as-of 2026-12-23

## Explaining a number

Add `--explain` to any run to list, on stderr, the standards values the run used, with their
source, clause and review date. The report on stdout is unchanged.

    cargo run -p retaining-wall -- --height 3 --explain
