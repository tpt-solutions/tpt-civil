# Examples

Input files and the reports they produce. Each report is generated with `--as-of 2026-12-23`, so
regenerating it gives the same file.

## Retaining wall (input files)

| Input | What it shows | Report |
|---|---|---|
| `retaining-wall/tall-cantilever.toml` | 4.5 m cantilever, 60 m long | `output/retaining-wall-tall-cantilever.txt` and `.json` |
| `retaining-wall/short-gravity.toml` | 2 m gravity wall, low surcharge | `output/retaining-wall-short-gravity.txt` |
| `retaining-wall/sloping-groundwater.toml` | sloping backfill, water table, batter | `output/retaining-wall-sloping-groundwater.txt` |

Run one:

    cargo run -p retaining-wall -- --input examples/retaining-wall/sloping-groundwater.toml --as-of 2026-12-23

Flags override the file, so this makes the wall 5 m tall:

    cargo run -p retaining-wall -- --input examples/retaining-wall/tall-cantilever.toml --height 5

## Reference reports (no input files yet)

These apps run their reference model. Their reports are in `output/`:
`road-reference.txt`, `drainage-reference.txt`, `water-supply-reference.txt`,
`dam-culvert-reference.txt`, `tunnel-reference.txt`, `airfield-reference.txt`, `port-reference.txt`,
`bridge-reference.txt` (the 3-span beam), and `bridge-box-40-60-40.txt` (a box girder with flags):

    cargo run -p bridge -- --type box --spans 40,60,40 --width 12 --as-of 2026-12-23

## Starting your own

    cargo run -p civil -- new retaining-wall --out my-wall.toml
    cargo run -p civil -- init-region --region AU --currency AUD --app retaining-wall --out my-region.toml

Edit the file, then run the app with `--input my-wall.toml` or `--standards my-region.toml`.

The reports are concept-level. Each one lists what was not checked; read that list before using a
number.
