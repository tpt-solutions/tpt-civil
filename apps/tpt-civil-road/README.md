# tpt-civil-road

Concept-level rural road: a horizontal alignment and vertical profile, a level-formation
section, pavement layers, earthworks from the existing ground, drainage allowances, and an
indicative bill of quantities (BOQ). The reference model is a 2 km rural road.

Concept level only. The app does not design pavements, check sight distance or superelevation,
or size drainage. The report lists what was not checked.

The package is `tpt-civil-road`. The binary is `road`.

## Running it

    cargo run -p tpt-civil-road -- --format csv
    cargo run -p tpt-civil-road -- --input examples/road/thicker-pavement.toml --as-of 2026-12-23

Formats: `text`, `json`, `csv`. Flags: `--out`, `--standards`, `--input`, `--as-of`, `--explain`.
Run `road --help` for the full list.

## Inputs

- The inputs describe the alignment (elements, start point and heading), the vertical profile
  (PVIs), the ground (points) and the cross-section templates. A list in the file replaces the
  reference list.
- Start from the template: `cargo run -p tpt-civil -- new road --out my-road.toml`.
- Examples: [examples/road/](../../examples/road/), with reports in [examples/output/](../../examples/output/).

Pavement width is taken as the formation width, including shoulders. The report notes this
simplification.

## Standards

- Default profile: `data/generic-si.toml` (placeholders, with provenance). The NZ example is `data/reference-nz.toml`.
- Generic profile: `data/generic-si.toml`.
- `--standards FILE` uses another profile. Rates have review dates, and stale rates are warned
  about in the report.

## Library

`tpt_civil_road` exposes `RoadInputs`, `build_report`, `reference_standards`, `standards_from`,
`to_json`, `to_text`, `boq_csv` and the `input_file` module. The web server uses these.

## Testing

    cargo test -p tpt-civil-road

Golden outputs and the profile tests are in `tests/`.

## Related crates

- [tpt-civil-linear](../../crates/tpt-civil-linear) for alignment, profile and earthworks.
- [tpt-civil-pavement](../../crates/tpt-civil-pavement) for the pavement layers, shared with the airfield app.
- [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-output](../../crates/tpt-civil-output) and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
