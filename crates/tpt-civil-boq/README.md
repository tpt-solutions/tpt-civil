# tpt-civil-boq

Indicative bill of quantities (BOQ). Each app turns its quantities into priced lines, then
this crate totals them. The rates come from a region profile through the `RateCatalogue` trait.

## What it provides

- **`RateCatalogue`**: a trait with `unit_rate(key)`, which returns the rate or `None`, and a
  method for the currency and tax basis printed on the BOQ. Each app implements it on top of its
  `StandardsSet`. A missing rate is reported as `BoqError::MissingRate`, not as a zero.
- **`BoqInput`**: one line to be priced (item, quantity, unit, rate key).
- **`BoqLine`**: a priced line.
- **`Boq`**: the priced lines and their totals, including the cost per unit of the app's main
  quantity.
- **`build_boq(...)`**: prices the lines. Its `main_quantity` argument is the quantity that the
  cost per unit divides by.
- **`BoqError`**: `MissingRate` for an unknown rate key, and `NonPositiveMainQuantity` when cost per
  unit would divide by zero or less.
- **`round2`**: rounding to 2 decimal places, ties towards positive infinity, as the JavaScript
  prototype's `Math.round` does, so the two can be compared.

## Rounding rules

- Quantities and costs are rounded to 2 decimal places.
- A line's cost is computed from the unrounded quantity.
- The total is the sum of the rounded line costs, then rounded.
- The cost per unit of the main quantity is the rounded total divided by the unrounded main
  quantity.

The BOQ is indicative. It is not a tender price.

## Using it

    [dependencies]
    tpt-civil-boq = { path = "../../crates/tpt-civil-boq" }

The library name is `tpt_civil_boq`.

## Testing

    cargo test -p tpt-civil-boq

## Related crates

- [tpt-civil-standards](../tpt-civil-standards) supplies the rates.
- [tpt-civil-output](../tpt-civil-output) writes the BOQ as CSV and XLSX.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
