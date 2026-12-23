# tpt-civil-retaining-wall

Concept-level retaining wall: a reinforced cantilever or an unreinforced gravity wall. It
derives the earth pressure, the geometry and the quantities from a few inputs, and prices them
into an indicative bill of quantities (BOQ).

Concept level only. Sliding, overturning, bearing, global stability, settlement and drainage are
**not checked**. Every report says so in its "not checked" list.

The package is `tpt-civil-retaining-wall`. The binary is `retaining-wall`.

## Running it

    cargo run -p tpt-civil-retaining-wall -- --type cantilever --height 3 --length 30
    cargo run -p tpt-civil-retaining-wall -- --input examples/retaining-wall/tall-cantilever.toml --as-of 2026-12-23

The first command prints a text report: inputs, derived quantities, an indicative BOQ and the
"Not checked" list.

Output formats: `--format text`, `json` or `csv`. With `--out FILE`, `pdf`, `dxf` and `xlsx` are
also available. Run `retaining-wall --help` for the full flag list.

## Inputs

Inputs come from flags or from a TOML file (`--input FILE`). Flags override the file. Missing keys
take the reference values, and unknown keys are errors.

- Start from the commented template: `cargo run -p tpt-civil -- new retaining-wall --out my-wall.toml`.
- Input keys are documented in the module's `RawParams` type and in `data/input-template.toml`.
- Examples with their reports are in [examples/retaining-wall/](../../examples/retaining-wall/),
  and the reports are in [examples/output/](../../examples/output/).

The model covers a cantilever and an unreinforced gravity wall. Sloping backfill, groundwater and
cantilever batter are optional, and off by default.

## Standards

- Default profile: `data/generic-si.toml`, placeholders with provenance, not from any country's code. It is not a
  design basis.
- Generic profile: `data/generic-si.toml`, currency-neutral.
- Use another profile with `--standards FILE`. See [docs/regions.md](../../docs/regions.md).

## Library

The library (`tpt_civil_retaining_wall`) exposes `RawParams`, `reference_standards`,
`standards_from`, and the `report` module (`build_report`, `to_text`, `to_json`, `boq_csv`,
`to_pdf`, `boq_xlsx`, `cross_section_dxf`). The web server runs this model for JSON inputs.

## Testing

    cargo test -p tpt-civil-retaining-wall

Golden outputs are in `tests/`, including a check against the earlier JavaScript prototype's grid.
Change them only with `TPT_UPDATE_GOLDEN=1`, and explain the change.

## Related crates

- [tpt-civil-core](../../crates/tpt-civil-core), [tpt-civil-standards](../../crates/tpt-civil-standards),
  [tpt-civil-boq](../../crates/tpt-civil-boq), [tpt-civil-output](../../crates/tpt-civil-output)
  and [tpt-civil-cli](../../crates/tpt-civil-cli).

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this app.
