# Scenario packs

Starter inputs for three common cases. Each is a complete input file for its app, so you can run it
as it is, copy it, and change what your case needs.

| File | App | What it is | Headline (reference profile, `--as-of 2026-12-23`) |
|---|---|---|---|
| `small-rural-road.toml` | road | 500 m straight, two lanes, reference cross-section and pavement | total BOQ 425511.57 NZD ex GST |
| `single-span-bridge.toml` | bridge | one 40 m beam span, 2 supports | total BOQ 686075.39 NZD ex GST |
| `residential-stormwater.toml` | drainage | about 1 ha of residential catchment (C 0.5) on the reference network | total BOQ 220429.22 NZD ex GST; outfall peak 0.143 m3/s |

Run one:

    cargo run -q -p tpt-civil-road -- --input examples/scenarios/small-rural-road.toml --as-of 2026-12-23

The full reports are in `examples/output/scenario-*.txt`. They are regenerated with the other
examples (`tools/regenerate-examples.sh`).

These are starting points, not designs. Their rates are the reference placeholders; use a region
profile with sourced values (see [docs/regions.md](../../docs/regions.md)) before you use a total.
