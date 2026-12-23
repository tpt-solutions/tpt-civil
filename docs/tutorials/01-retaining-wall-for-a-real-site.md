# Tutorial 1: a retaining wall for a real site

Time: about ten minutes. You will size a cantilever wall from your site's numbers, read the
result, see what is not checked, and compare two heights.

You need Rust installed (the version is in `rust-toolchain.toml`). Run everything from the
repository root.

## 1. Start from the starter file

    cargo run -q -p tpt-civil -- new retaining-wall --out my-wall.toml

The file is commented. Every key is optional; a missing key takes the reference value.

## 2. Put in your site's numbers

Open `my-wall.toml` and set what you know:

- `height_m`: the retained height, 0.5 to 12 m.
- `length_m`: the length of the wall, 1 to 5000 m.
- `surcharge_kpa`: any live load behind the wall (traffic, stock), 0 to 50 kPa.
- `backfill_slope_deg` and `water_table_depth_m`, if the ground slopes or there is a water table.

A value outside its range is rejected, not clamped. The error names the field.

## 3. Run it

    cargo run -q -p tpt-civil-retaining-wall -- --input my-wall.toml --as-of 2026-12-23

You get inputs, derived quantities (stem and base sizes, earth thrust), an indicative bill of
quantities with totals, warnings, and a **Not checked** list. Read the Not checked list first. It
is what this model does not check, and it is the part that matters most before anyone uses a number.

To see where every number comes from, add `--explain`. The standards values used are listed on
stderr, with their source, clause and review date:

    cargo run -q -p tpt-civil-retaining-wall -- --input my-wall.toml --as-of 2026-12-23 --explain > /dev/null

## 4. Save a copy you can compare

    cargo run -q -p tpt-civil-retaining-wall -- --input my-wall.toml --as-of 2026-12-23 --format json --out wall-a.json

## 5. Try a taller wall and compare

Make a copy, change `height_m` (say to 4.0), and run it to `wall-b.json`. Then:

    cargo run -q -p tpt-civil -- diff wall-a.json wall-b.json

`diff` lists each value that changed, with its old and new value, and exits 1 when anything changed.

## 6. Or sweep the height in one command

    cargo run -q -p tpt-civil -- sweep --app retaining-wall --input my-wall.toml --vary height_m --from 2 --to 5 --steps 4 --objective boq.total:min --as-of 2026-12-23

The rows show the cost at each height. `*` marks the Pareto set: the runs that no other run beats
on every objective. With one objective (cost), that is the cheapest run. The sweep output ends with
how many runs are in the set and how many failed.

## 7. Check the standards behind it

The wall's rates and design values come from a standards profile. To see which values are reviewed
and who owns them:

    cargo run -q -p tpt-civil -- profile status apps/tpt-civil-retaining-wall/data/reference-nz.toml --app retaining-wall

The default profile's values are placeholders (and none is reviewed yet); the same check works on `generic-si.toml`, so the footer counts them that way. Do not treat
the reference numbers as a price. Use a region profile with sourced values (see
[regions.md](../regions.md)).

## What you have now

A repeatable wall estimate with its inputs, its standards, and its limits written down. Send the
report with the Not checked list, and the design basis line at the end, so the reader can see what
it was based on.
