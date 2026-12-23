# tpt-civil-drainage

Concept-level stormwater. The app computes rational-method runoff, sizes a gravity pipe network
with full-bore Manning flow, sizes a detention pond at the outfall, and prices the result as an
indicative bill of quantities (BOQ).

Simplifications, which every report lists:

- One design inlet time for all links. There is no time-of-concentration iteration.
- Full-bore pipe capacity.
- A placeholder IDF curve.
- The cover check is applied at the upstream ends only.

Concept level only. This is not a drainage design.

The package is `tpt-civil-drainage`. The binary is `drainage`.

## Running it

    cargo run -p tpt-civil-drainage -- --format text --as-of 2026-12-23
    cargo run -p tpt-civil-drainage -- --input examples/drainage/no-detention.toml --as-of 2026-12-23

Formats: `text`, `json`, `csv`. Run `drainage --help` for the flags.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new drainage --out my-drainage.toml`.
- The network is a list of nodes and links. A list in the file replaces the reference list.
- Examples: [examples/drainage/](../../examples/drainage/). Reports are in [examples/output/](../../examples/output/).

## Method

- Peak flow: rational method, `Q = i·A / 3.6` in m³/s, with `i` in mm/h and `A` in km².
- Pipe size: the smallest standard diameter whose full-bore Manning capacity carries the flow,
  from the catalogue in the profile.
- Detention: rational storage method. The allowable outflow is the pre-development peak at the
  reference duration, and only storms at least that long are tested.

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a design basis. The NZ example is `data/reference-nz.toml`.
- Generic profile: `data/generic-si.toml`.
- Standard concrete pipe sizes, in millimetres, each with a rate key.

## Library

`tpt_civil_drainage` exposes `DrainageInputs`, `build`, `reference_standards`, `standards_from`,
`to_json`, `to_text`, `boq_csv` and the `input_file` module.

## Testing

    cargo test -p tpt-civil-drainage

Golden outputs are in `tests/golden_outputs.rs`.

## Related crates

- [tpt-civil-network](../../crates/tpt-civil-network) for the network graph and Manning sizing.
- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
