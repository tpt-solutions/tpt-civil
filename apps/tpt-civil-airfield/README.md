# tpt-civil-airfield

Concept-level airfield pavement. The app lays out runway and taxiway rectangles, chooses a
pavement layer set for each surface by aircraft class from a design-rule table, computes the
volume of each layer from the shared [tpt-civil-pavement](../../crates/tpt-civil-pavement) crate,
and prices the result as an indicative bill of quantities (BOQ). The main quantity is the total
pavement area in square metres.

The class table is a placeholder, not a design. No CBR, traffic or aircraft loading is applied.

Concept level only.

The package is `tpt-civil-airfield`. The binary is `airfield`.

## Running it

    cargo run -p tpt-civil-airfield -- --format text --as-of 2026-12-23
    cargo run -p tpt-civil-airfield -- --input examples/airfield/longer-runway.toml --as-of 2026-12-23

Formats: `text`, `json`, `csv`. Run `airfield --help` for the flags.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new airfield --out my-airfield.toml`.
- The aircraft classes in the standards file are listed lightest first.
- Examples: [examples/airfield/](../../examples/airfield/). Reports are in [examples/output/](../../examples/output/).

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a design basis. The NZ example is `data/reference-nz.toml`.
- Generic profile: `data/generic-si.toml`.
- The design-rule table and the rates are typed standards values with their own provenance.

## Library

`tpt_civil_airfield` exposes `AirfieldInputs`, `Report`, `build`, `reference_standards`,
`standards_from`, `to_json`, `to_text`, `boq_csv` and the `input_file` module.

## Testing

    cargo test -p tpt-civil-airfield

Golden outputs are in `tests/golden_outputs.rs`.

## Related crates

- [tpt-civil-pavement](../../crates/tpt-civil-pavement) for the layer volumes, shared with the road app.
- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
