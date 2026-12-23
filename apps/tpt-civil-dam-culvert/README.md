# tpt-civil-dam-culvert

Concept-level culvert, weir and small dam. Three assets share one standards file, one bill of
quantities and one report:

- **Culvert**: a single circular concrete barrel, sized by the headwater it allows.
- **Weir**: a sharp-crested weir, with its crest length from the Francis formula.
- **Dam**: a lumped embankment with a spillway. Its head comes from the design flood.

Concept level only. Every coefficient is a project assumption to be checked against its
reference before use.

The package is `tpt-civil-dam-culvert`. The binary is `dam-culvert`.

## Running it

    cargo run -p tpt-civil-dam-culvert -- --format text --as-of 2026-12-23
    cargo run -p tpt-civil-dam-culvert -- --input examples/dam-culvert/larger-flood.toml --as-of 2026-12-23

Formats: `text`, `json`, `csv`. Run `dam-culvert --help` for the flags.

## Inputs

- Start from the template: `cargo run -p tpt-civil -- new dam-culvert --out my-structure.toml`.
- The template is `data/input-template.toml`. It reproduces the reference model.
- Examples: [examples/dam-culvert/](../../examples/dam-culvert/). Reports are in [examples/output/](../../examples/output/).

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a
  design basis.
- Generic profile: `data/generic-si.toml`.
- The culvert uses a standard catalogue of concrete barrel sizes, in ascending order. Each size has
  its own rate key in the profile.

## Library

`tpt_civil_dam_culvert` exposes `AssetInputs`, `build`, `reference_standards`,
`standards_from`, `to_json`, `to_text`, `boq_csv` and the `input_file` module. It also has
`culvert`, `weir` and `dam` modules.

## Testing

    cargo test -p tpt-civil-dam-culvert

Golden outputs are in `tests/golden_outputs.rs`.

## Related crates

- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
