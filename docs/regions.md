# Regions, currencies and standards profiles

tpt-civil is not tied to one country. Every number that depends on a place (design rules,
coefficients, rates, currency) lives in a **standards profile**: a TOML file read at run time. The
code is the same everywhere; the profile is what changes.

Each app ships two profiles in its `data/` folder:

- `generic-si.toml`: the **default**. Placeholder values with region `GEN` and currency `CUR`, from no country's code, so the tools run in any region. Its rates are relative placeholders, not prices. It is not a design basis.
  Copy it as the starting point for a real region (see below).
- `reference-nz.toml`: the same placeholder values, labelled New Zealand (NZD, ex GST), as an example of a
  region profile. It is not a design basis, and it does not make the software New Zealand-specific.

## Using a profile

Every app's command-line tool accepts `--standards FILE`:

```sh
road --format text --standards my-region.toml
cargo run -p tpt-civil-tunnel -- --format json --standards my-region.toml --out tunnel.json
```

Without the option, the generic default (`generic-si.toml`) is used. The report always states which profile
produced it (`standards` in JSON, the currency heading in text and CSV).

## What a profile must contain

1. **`[meta]` with `region` and `currency`.** Loading fails without them. The loader tells you
   which one is missing.
   - `region`: a short code, e.g. `NZ`, `AU`, `GB`, `US`.
   - `currency`: the ISO code, e.g. `NZD`, `AUD`, `GBP`, `USD`.
   - `tax_label` (optional): how the rates are stated, e.g. `ex GST`, `ex VAT`, `excl. sales tax`.
     Printed on every BOQ, e.g. `Total (USD excl. sales tax)`.
2. **Every value the app reads.** The reference profile is the complete list for each app: copy
   it and change the numbers. A missing key is reported by name when the app runs.
3. **Provenance for every value.** Each `[values.*]` entry needs `value`, `unit`, `source`,
   `clause` and `date_checked`. `source` should name the document, edition and clause that gave
   the number. Use `project assumption` only when no document applies, and say so in `clause`.
   `date_checked` is `YYYY-MM-DD`; an empty date raises a "not yet reviewed" warning on rates.

## Making a profile for a new region

1. Copy `apps/tpt-civil-<app>/data/reference-nz.toml` for each app you use, or use one file for all apps
   that share the key names.
2. Set `region`, `currency` and `tax_label` in `[meta]`.
3. Replace each value with the number from your region's design code or rate source, and fill in
   `source`, `clause` and `date_checked`.
4. Run the app with `--standards` and read the report. Every output lists what was **not**
   checked, and the warnings name any rate that has not been reviewed.
5. For the bridge, choose the loading basis for your region (`loading_*.toml`). Those files are
   reference only: no load values are entered yet.

## Rate keys

Rate keys are named by the work item and unit, for example `rate_concrete_per_m3`, with no currency
in the name. The currency comes from `[meta]`, so the same key works in any currency. Renamed from
the `_nzd` names in this release: a profile written before then must rename its rate keys.

## Limits to know about

- **Units are SI only** (metres, m³/s, kPa, kW, money as plain numbers). A profile
  cannot switch to imperial units. Doing so needs a unit layer and is a decision for the owner.
- **Number formatting uses a full stop as the decimal point** in text and CSV output, whatever the
  region. Spreadsheets in some locales will need a locale-aware import.
- **Design methods are fixed in code.** A profile changes the numbers the methods use, not the
  method. Where a region's method differs (for example a different bridge loading model), the
  app needs new code, not just a new profile. Such apps say so in their *Not checked* list.
- **No profile in this repository has been checked against its source.** The reference values are
  placeholders. Do not use any profile's output for design or tender without an engineer's review.

## Checking a profile

`cargo test --workspace` loads every bundled profile and runs the golden outputs. To check your
own profile against the bundled model, run the apps with `--standards` and compare the output
structure. A profile that loads and prices every line is structurally valid; it is not thereby
correct.

## Owners and review status

Each value in a profile can carry an `owner`: the person or role responsible for it. It is empty
until someone is assigned. `civil init-region` puts an empty `owner` line on every value, and lists
the values still to fill in.

Check the state of a profile at any time:

```sh
civil profile status my-region.toml --app road
```

Each value shows one of: `reviewed`, `due soon` (it reaches its 12-month limit within the days given by
`--due-within`), `over 12 months`, `not reviewed`, or `placeholder`. The footer counts them and
the values with no owner.

To catch reviews that are about to lapse, run it with `--due-within DAYS`. It exits 1 when a value
is due within that many days or is already over. The weekly `review-dates` workflow does this for
the bundled profiles and opens an issue when it fails.
