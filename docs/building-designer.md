# Building designer: definition

Status: **proposed**. Not built. Owner review needed before any code (see "Decisions for the owner").

## Purpose

A concept-level quantity and cost model for a simple multi-storey building frame: a rectangular
plan on a column grid, with floors, columns, beams, slabs and foundations. It answers "what does
this building's frame roughly contain and cost?" for option comparison, the same role the other
apps play for their assets.

It is **not** a structural design tool. It does not check loads, member capacity, stability,
fire, acoustics, services or the building code. It exists in this repository mainly to prove that
`civil-core` and the standards-profile system work for an asset class other than civil works.

## Scope for version 1

In:
- One rectangular plan, uniform storey height, regular column grid.
- Frame elements: columns (one per grid node, per storey), beams (along grid lines), floor slabs
  (one per storey), ground-floor pads under columns.
- Quantities: concrete (m³), formwork (m²), reinforcement (t), excavation (m³) for pads.
- BOQ with the same line structure and currency handling as the other apps, from a standards
  profile.
- Text, JSON and CSV output; the same caveat and not-checked list as the other apps.

Out (not in version 1):
- Walls, cladding, roof, stairs, lifts, services, openings, non-rectangular plans.
- Any load, member or code check, or any choice between structural systems.
- Irregular grids, transfer structures, seismic detailing.

## Inputs (validated, out-of-range rejected, not clamped)

| Input | Unit | Proposed range | Default |
|---|---|---|---|
| storeys | count | 1 to 10 | 3 |
| plan length | m | 6 to 200 | 30 |
| plan width | m | 6 to 200 | 18 |
| storey height | m | 2.7 to 5.0 | 3.2 |
| bay spacing (both directions) | m | 4 to 12 | 6 |

The bay spacing is one value for both directions in version 1; the grid is `ceil(length / bay)`
by `ceil(width / bay)` bays, so the grid counts are whole numbers.

## Derived quantities (formulas)

Let `nx = ceil(L / bay)`, `ny = ceil(W / bay)`, `n` = storeys, `h` = storey height.

- Column nodes per level: `(nx + 1)(ny + 1)`. Columns: nodes × `n`, each of height `h`.
- Beam lines: `(nx + 1)` lines of length `W` and `(ny + 1)` lines of length `L`, per level,
  each over `n` levels. Beam length per level = `(nx + 1) W + (ny + 1) L`.
- Slabs: plan area `L × W` per storey, `n` storeys.
- Pads: one per ground-level column node, `(nx + 1)(ny + 1)`, each `pad_size × pad_size × pad_depth`.
- Concrete = columns + beams + slabs + pads. Formwork = surface of each element (proposed simple
  rule: 2 × section perimeter × length for beams and columns, 2 × area for slabs' soffit only).
- Reinforcement = concrete × a rebar density (profile value).
- Excavation = pad volumes plus an allowance around the pads, profile values.

Section sizes (column, beam, slab, pad) are profile values, not inputs in version 1.

## Standards profile keys

A `generic-si.toml`-style profile with these values, each with provenance:

- Section and thickness values: column size, beam width and depth, slab thickness, pad size and depth,
  starting as project assumptions.
- `rebar_kg_per_m3`, `formwork` rule factors, excavation allowance.
- Rates keyed `rate_*` as in the other apps (currency-neutral names).
- `[meta]` with `region`, `currency`, `tax_label`, and a concrete grade label.

## How it uses civil-core and the shared crates

- `civil-core`: `AssetModel` (validate, derive), `validate` helpers (`check_range`), `ValidationError`.
  Nothing new is needed in `civil-core`; if something is, that is an API change for the owner.
- `civil-standards`: profile loading and provenance.
- `civil-boq`: BOQ lines and totals.
- `civil-output`: CSV, text and JSON writers. The PDF and DXF writers are not required in version 1.
- `civil-pavement` and `civil-linear` are not used.

## Acceptance criteria for version 1

1. Validation rejects every out-of-range input with a named field (tests for each boundary).
2. Grid counts and element totals match hand calculations for at least two plans (one square, one
   with a remainder in the bay count).
3. The default plan (3 storeys, 30 × 18 m, 6 m bays) has a golden JSON output, regenerated only
   with `TPT_UPDATE_GOLDEN=1`.
4. Running with the generic profile and with the reference profile both succeed; output names the
   profile's currency.
5. The output lists the not-checked items (loads, member capacity, stability, code compliance,
   fire, services) and the concept-level caveat.
6. `cargo fmt`, `clippy -D warnings`, `cargo test --workspace`, `cargo deny check` and `cargo audit`
   pass.

## Decisions for the owner

1. **Is this app wanted at all?** The TODO item is marked low priority. If not, drop it and remove
   the TODO line.
2. **Ranges and defaults** in the table above.
3. **Single bay spacing, or separate x and y?** Proposed: single, for version 1.
4. **Section sizes as inputs or profile values?** Proposed: profile values, to keep version 1 small.
5. **Plan name:** `building` (proposed crate `apps/building`) or `building-frame`, to say what it is.

## Not checked (for the report)

Loads and load combinations, member capacity and deflection, stability and robustness, foundation
bearing and settlement, fire resistance, acoustics, services and openings, seismic detailing, and
compliance with any building code. A qualified structural engineer must check every quantity.
