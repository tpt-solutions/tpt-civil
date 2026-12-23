# tpt-civil-tunnel

Concept-level tunnel. The app takes a horizontal alignment and a grade line from
[tpt-civil-linear](../../crates/tpt-civil-linear), builds a circular or horseshoe section with a
lining thickness rule, decides between bored and cut-and-cover construction by cover depth,
computes excavation and lining quantities by chainage, compares three options, and prices the
result as an indicative bill of quantities (BOQ).

Simplifications, which every report lists:

- One section along the whole tunnel.
- Lining thickness from a span rule, not from a ground load check.
- Quantities by segment midpoint.
- Cover to crown only: no ground classes, groundwater or settlement.

Concept level only. This is not a tunnel design.

The package is `tpt-civil-tunnel`. The binary is `tunnel`.

## Running it

    cargo run -p tpt-civil-tunnel -- --format text --as-of 2026-12-23
    cargo run -p tpt-civil-tunnel -- --input examples/tunnel/circular-bore.toml --as-of 2026-12-23
    cargo run -p tpt-civil-tunnel -- --ground examples/site/tunnel-ground.csv --as-of 2026-12-23
    cargo run -p tpt-civil-tunnel -- --survey examples/site/tunnel-survey.csv --as-of 2026-12-23

`--ground FILE` reads a chainage and elevation profile. `--survey FILE` reads `x,y,z` survey
points and converts them to a chainage profile, using [tpt-civil-gis](../../crates/tpt-civil-gis).
Formats: `text`, `json`, `csv`. Run `tunnel --help` for the flags.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new tunnel --out my-tunnel.toml`.
- The alignment and grade line must agree in length. The check has a small tolerance.
- Examples: [examples/tunnel/](../../examples/tunnel/). Sample site files are in
  [examples/site/](../../examples/site/). Reports are in [examples/output/](../../examples/output/).

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a design basis. The NZ example is `data/reference-nz.toml`.
- Generic profile: `data/generic-si.toml`.

## Library

`tpt_civil_tunnel` exposes `TunnelInputs`, `Report`, `build`, `reference_standards`,
`standards_from`, `to_json`, `to_text`, `boq_csv` and the `input_file` module.

## Testing

    cargo test -p tpt-civil-tunnel

Golden outputs are in `tests/golden_outputs.rs`.

## Related crates

- [tpt-civil-linear](../../crates/tpt-civil-linear) for the alignment, grade line and quantities.
- [tpt-civil-gis](../../crates/tpt-civil-gis) for the site files.
- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
