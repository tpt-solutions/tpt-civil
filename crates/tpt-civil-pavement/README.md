# tpt-civil-pavement

Pavement layers shared by the road and airfield apps. It holds the layer thicknesses, checks
them against an accepted range, and computes the volume of each layer for a given area.

The crate was split out of the road app when the airfield app needed the same layers. Each app
still chooses its own thicknesses. This crate does no pavement design, and it applies no
traffic, CBR or aircraft loading.

## What it provides

- **`Layers`**: asphalt, base and subbase thicknesses in millimetres, from the top down.
  `Layers::new(asphalt_mm, base_mm, subbase_mm)` checks each layer against `LAYER_RANGE_MM`
  (50 mm to 1000 mm) and returns a `ValidationError` naming the bad layer.
- **`total_mm()`**: the total thickness.
- **`volumes_m3(area_m2)`**: the volume of each layer, returned as `(asphalt, base, subbase)` in
  cubic metres for an area in square metres.

## Using it

    [dependencies]
    tpt-civil-pavement = { path = "../../crates/tpt-civil-pavement" }

The library name is `tpt_civil_pavement`.

## Testing

    cargo test -p tpt-civil-pavement

## Related crates

- [apps/tpt-civil-road](../../apps/tpt-civil-road) and [apps/tpt-civil-airfield](../../apps/tpt-civil-airfield)
  use this crate.
- [tpt-civil-core](../tpt-civil-core) for `ValidationError`.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
