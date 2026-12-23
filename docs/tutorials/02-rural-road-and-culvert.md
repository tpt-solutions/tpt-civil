# Tutorial 2: a rural road and a culvert

Time: about fifteen minutes. You will estimate a road from a starter file, estimate a culvert, and
read what the culvert's BOQ covers.

Run everything from the repository root.

## 1. The road

Start from the starter file:

    cargo run -q -p tpt-civil -- new road --out my-road.toml

The road is a list of alignment elements (tangents and curves), a vertical profile, the existing
ground, and cross-sections. Change one thing to start: the pavement layers, under `[layers]`, in
millimetres. Run it:

    cargo run -q -p tpt-civil-road -- --input my-road.toml --as-of 2026-12-23

The report gives the length, cut and fill from the ground, the pavement, the drainage allowance and
the BOQ. Read the Not checked list before using any quantity.

Make the PDF for a client or a colleague. The PDF carries the same text, including the Not checked
list and the design basis:

    cargo run -q -p tpt-civil-road -- --input my-road.toml --as-of 2026-12-23 --format pdf --out my-road.pdf

## 2. The culvert

    cargo run -q -p tpt-civil -- new dam-culvert --out my-culvert.toml
    cargo run -q -p tpt-civil-dam-culvert -- --input my-culvert.toml --as-of 2026-12-23

The dam-culvert app sizes three things with one set of standards: a culvert (a single barrel, sized
by its inlet and outlet headwater), a weir (its crest length at the design head), and a small dam
(its volume and spillway at the design flood).

**Read this before you use its BOQ.** The app reports one bill of quantities for all three. The
text report lists the culvert's lines as the ones that start "Culvert barrel", the weir's as
"Weir", and the dam's as "Dam". The total is therefore the total of the three, not the culvert
alone. The JSON output splits the BOQ for you: under `boq.by_asset` there are `culvert`, `weir`
and `dam` totals.

Change the design flood to see how the culvert size responds. The starter file has
`design_flood_m3s = 120.0`. Save the current result first, then change the value and save again:

    cargo run -q -p tpt-civil-dam-culvert -- --input my-culvert.toml --as-of 2026-12-23 --format json --out culvert-a.json

Edit `design_flood_m3s` in `my-culvert.toml` (try 150.0), then run:

    cargo run -q -p tpt-civil-dam-culvert -- --input my-culvert.toml --as-of 2026-12-23 --format json --out culvert-b.json
    cargo run -q -p tpt-civil -- diff culvert-a.json culvert-b.json

## 3. Put the road and the culvert on one stretch

A corridor file lists components with their chainage. See `examples/corridor/option-a.toml` for the
format: each component names an app, an input file, and a start and end chainage. The corridor
command totals the BOQs and checks the chainage ranges:

    cargo run -q -p tpt-civil -- corridor examples/corridor/option-a.toml --as-of 2026-12-23

Use this for roads and bridges on the same stretch. It reports overlaps as notes, because a culvert
crosses a road at one point and a bridge sits on a road by design. Every component's own input must
agree with the chainage you write in the corridor file: the apps do not read the chainage back.

## What you have now

A road estimate with its PDF, a culvert estimate with a clear reading of its BOQ, and, if you need
it, one combined total for the stretch.
