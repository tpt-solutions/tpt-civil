# tpt-civil-water-supply

Concept-level water supply. A distribution tree is fed from a reservoir. The app sizes the pipes
with Hazen-Williams headloss, checks velocity and gradient limits, selects a pump where the
downstream pressure needs one, sizes the reservoir storage, and prices the result as an
indicative bill of quantities (BOQ).

Concept level only. The report lists the simplifications and what was not checked.

The package is `tpt-civil-water-supply`. The binary is `water-supply`.

## Running it

    cargo run -p tpt-civil-water-supply -- --format text --as-of 2026-12-23
    cargo run -p tpt-civil-water-supply -- --input examples/water-supply/higher-reservoir.toml --as-of 2026-12-23

Formats: `text`, `json`, `csv`. Run `water-supply --help` for the flags.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new water-supply --out my-water.toml`.
- The network is a tree rooted at the reservoir. A list in the file (nodes, links, pump curve)
  replaces the reference list.
- Examples: [examples/water-supply/](../../examples/water-supply/). Reports are in [examples/output/](../../examples/output/).

## Method

- Pipe sizes: Hazen-Williams headloss, velocity and gradient, with each pipe taken from the
  standard water main catalogue in the profile.
- Pump: where a downstream node is short of pressure, the head is set by the pressure deficit and
  power follows from the hydraulic power constant.
- Storage: from the reservoir's storage inputs and the demand.

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a design basis. The NZ example is `data/reference-nz.toml`.
- Generic profile: `data/generic-si.toml`.
- Standard water main sizes, in millimetres, each with a rate key.

## Library

`tpt_civil_water_supply` exposes `WaterInputs`, `build`, `reference_standards`, `standards_from`,
`to_json`, `to_text`, `boq_csv`, the `input_file` module and `Pump` (a head-flow curve).

## Testing

    cargo test -p tpt-civil-water-supply

Golden outputs are in `tests/golden_outputs.rs`.

## Related crates

- [tpt-civil-network](../../crates/tpt-civil-network) for the tree and Hazen-Williams hydraulics.
- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
