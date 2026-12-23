# Tutorial 3: from an input file to a PDF, with a diff

Time: about five minutes. You will change one input, see exactly what moved, and send a PDF.

Run everything from the repository root.

## 1. Make an input file

    cargo run -q -p tpt-civil -- new road --out option-a.toml

## 2. Save the current result

    cargo run -q -p tpt-civil-road -- --input option-a.toml --as-of 2026-12-23 --format json --out option-a-before.json

Use a fixed `--as-of` date, so that the same inputs always give the same report. Without one, the
report uses today's date.

## 3. Change one thing

In `option-a.toml`, change the asphalt thickness under `[layers]` (for example from 100 to 150 mm).
Save the file, then run again:

    cargo run -q -p tpt-civil-road -- --input option-a.toml --as-of 2026-12-23 --format json --out option-a-after.json

## 4. See exactly what changed

    cargo run -q -p tpt-civil -- diff option-a-before.json option-a-after.json

Each changed value is listed with its path, its old value and its new value. Added and removed values
are listed too. The command exits 1 when anything changed, which is useful in a script.

The `design_basis` value also changes, because the inputs changed. That is the point of it: two
reports with the same design basis came from the same inputs.

## 5. Send a PDF

    cargo run -q -p tpt-civil-road -- --input option-a.toml --as-of 2026-12-23 --format pdf --out option-a.pdf

The PDF is the text report, laid out on A4. The caveat is at the top and the Not checked list is
near the top, on the first page. Open it and check.

## 6. Check the standards before you send it

    cargo run -q -p tpt-civil -- profile check apps/tpt-civil-road/data/reference-nz.toml --app road --as-of 2026-12-23

Errors fail the check. Warnings say which values have no review date yet.

## What you have now

A change you can explain, a diff you can show, and a PDF for the reader. Keep the two JSON files with
the PDF, so anyone can reproduce the numbers.
