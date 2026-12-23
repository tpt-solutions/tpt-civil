# tpt-civil-linear

Linear works: horizontal alignment, vertical profile, cross-section templates, and earthworks
quantities per chainage interval. Used by the road and tunnel apps.

Concept level. This crate computes geometry and quantities. It is not a design check.

## What it provides

- **Horizontal alignment** (`horizontal`): `Alignment::new(start, start_heading_deg, elements)`
  builds a line from tangents and circular curves. It rejects empty input, non-finite numbers,
  zero-length tangents, radii outside `MIN_RADIUS_M` (5 m) to `MAX_RADIUS_M` (100 000 m), and
  deflections of zero or 180 degrees or more. `point_at(chainage)` returns the point and heading
  at a chainage, and `length_m()`, `end_point()` and `end_heading_deg()` describe the whole line.
- **Vertical profile** (`vertical`): `Pvi` points of intersection joined by grades and vertical
  curves. `vertical_profile(pvis)` builds a `VerticalProfile`.
- **Ground profile** (`quantities`): `GroundProfile::new(points)` holds the existing ground as
  chainage and elevation pairs. `elevation_at(chainage)` interpolates.
- **Cross-section templates** (`section`): `SectionTemplate` gives the formation width and the
  cut and fill areas for a depth. `TemplateSchedule` varies the template along the chainage.
- **Quantities** (`quantities`): `earthworks(profile, ground, templates, interval_m)` computes
  cut, fill and related quantities for each chainage interval by the average end area method.
  The interval must be between 1 m and 500 m.
- **Input** (`input`): `RawAlignment`, `RawElement`, `RawPvi`, `RawPoint`. They are the file
  format. `build()` checks them and makes the typed geometry, so a file cannot skip the
  cross-checks that the reference model applies.

Errors are `LinearError`. Input range problems are reported as `ValidationError`, re-exported
from `tpt-civil-core`.

## Using it

    [dependencies]
    tpt-civil-linear = { path = "../../crates/tpt-civil-linear" }

The library name is `tpt_civil_linear`.

## Testing

    cargo test -p tpt-civil-linear

## Related crates

- [tpt-civil-core](../tpt-civil-core) for `ValidationError`.
- [tpt-civil-gis](../tpt-civil-gis) reads survey data into the ground profile.
- [apps/tpt-civil-road](../../apps/tpt-civil-road) and [apps/tpt-civil-tunnel](../../apps/tpt-civil-tunnel)
  use this crate.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
