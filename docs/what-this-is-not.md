# What tpt-civil is not

tpt-civil gives **concept-level** numbers. It helps you compare options early, before anyone has
designed the asset. It shows how quantities and costs move when you change an input. It is not an
answer you can build from or bid on.

## It is not a design

- It does not produce drawings, specifications or construction details.
- It does not check that a structure is safe. Each report has a "Not checked" list; read it. For a
  retaining wall it includes sliding, overturning, bearing pressure, slope stability and settlement.
- It does not replace a qualified engineer. Every quantity and cost must be checked by one before
  anyone relies on it.

## It is not a price

- Rates are placeholders or indicative until a standards profile with dated, sourced values is used.
  A report that still uses placeholder rates says so in its warnings.
- The totals are indicative. They exclude many items a real contract would include (see each
  report's list). They are not a tender, a quote or a budget.
- Costs are in the currency of the profile in use. The NZ example profile (`reference-nz.toml`) is New Zealand dollars; the default is an unlabelled placeholder currency
  excluding GST, and it has not yet been reviewed against the codes it cites.

## It is not a site investigation

- Ground conditions, groundwater, traffic, rainfall and loads are inputs you give it. It does not
  measure or survey anything. Check the input against real site data before you trust a result.

## What it is good for

- Comparing two or three options on the same basis: a taller wall against a shorter one, a larger
  culvert, a longer runway.
- Seeing which input moves the result most (`civil tornado`).
- Keeping a record: each report carries a design basis line, so the same numbers can be reproduced
  later from the same inputs, profile and tool version.

If a report does not say what it has checked, do not use it for a decision until someone who can
check it has.
