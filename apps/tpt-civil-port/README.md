# tpt-civil-port

Concept-level wharf. The app lays out a pile grid under a rectangular deck, places fender units
along the berth face, computes in-situ dredging to the design depth plus overdredge over the apron
footprint, and prices the result as an indicative bill of quantities (BOQ). The main quantity is
the deck area in square metres.

Simplifications, which every report lists:

- Piles sit on a regular grid, with edge piles at the deck edges.
- Pile length is an input, not derived from the soil.
- No berthing, mooring, wave or vessel loads.
- The deck is a solid slab.

Concept level only. This is not a wharf design.

The package is `tpt-civil-port`. The binary is `port`.

## Running it

    cargo run -p tpt-civil-port -- --format text --as-of 2026-12-23
    cargo run -p tpt-civil-port -- --input examples/port/deeper-berth.toml --as-of 2026-12-23

Formats: `text`, `json`, `csv`. Run `port --help` for the flags.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new port --out my-wharf.toml`.
- Dimensions are in metres.
- Examples: [examples/port/](../../examples/port/). Reports are in [examples/output/](../../examples/output/).

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a design basis. The NZ example is `data/reference-nz.toml`.
- Generic profile: `data/generic-si.toml`.

## Library

`tpt_civil_port` exposes `WharfInputs`, `Report`, `build`, `reference_standards`,
`standards_from`, `to_json`, `to_text`, `boq_csv` and the `input_file` module.

## Testing

    cargo test -p tpt-civil-port

Golden outputs are in `tests/golden_outputs.rs`.

## Related crates

- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
