# tpt-civil-bridge

Concept-level road bridge: span arrangement, superstructure type, substructure (piers,
abutments and foundations), bearings and expansion joints, and an indicative bill of quantities
(BOQ).

Composition is plain function calls in dependency order: span, then superstructure, then
substructure, then bearings, then BOQ.

Concept level only. Loads, stability, bearing capacity, seismic response and durability are
**not checked**.

The package is `tpt-civil-bridge`. The binary is `bridge`.

## Running it

    cargo run -p tpt-civil-bridge -- --type box --spans 40,60,40 --width 12 --as-of 2026-12-23
    cargo run -p tpt-civil-bridge -- --input examples/bridge/box-girder.toml --as-of 2026-12-23

Flags: `--type` (the superstructure type), `--spans` (comma-separated span lengths in metres),
`--width`, and the other inputs shown by `bridge --help`. Formats: `text`, `json`, `csv`.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new bridge --out my-bridge.toml`.
- Examples: [examples/bridge/](../../examples/bridge/), with reports in [examples/output/](../../examples/output/).
- The span arrangement decides the depth, which is taken from the longest span. Concrete and steel
  quantities follow from the depth and the deck area.

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a
  design basis.
- Generic profile: `data/generic-si.toml`.
- `--standards FILE` uses another profile.

## Library

`tpt_civil_bridge` exposes `BridgeInputs`, `Model`, `build`, `reference_standards`,
`input_file::from_toml_str`, `to_json`, `to_text` and `boq_csv`.

## Testing

    cargo test -p tpt-civil-bridge

Golden outputs are in `tests/golden_outputs.rs`, with further tests alongside them in `tests/`.

## Related crates

- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
