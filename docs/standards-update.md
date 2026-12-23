# Updating standards values and rates

Every number that comes from a standard, a rule of thumb or a rate lives in a TOML file under
`apps/tpt-civil-<app>/data/` (or a shared standards file). Code never hard-codes these values. This page says
how a value changes, who changes it, and what the checks do.

## Who
- The **repo owner** approves each change to a value that affects a result.
- Rates from a supplier, quote or cost index need the source named before they are used.

## Steps to change a value
1. Edit the value in the TOML file. Keep the provenance fields complete:
   - `value` and `unit`
   - `source`: the document, dataset or quote (name, edition or date)
   - `clause`: the clause, table or section, or a note such as `project assumption`
   - `date_checked`: the date a person last checked the value against its source, `YYYY-MM-DD`
2. Run `cargo test --workspace`. Golden outputs will fail if a result moved. That is the point.
3. If the change is intended, regenerate the golden files for that app only:
   `TPT_UPDATE_GOLDEN=1 cargo test -p <app> --test golden_outputs`
   Review the diff of the golden files before committing them.
4. Commit the TOML change and the golden files in one commit, with the source in the message.

## What the checks do
- `tpt-civil-standards::stale_warnings` adds a warning to every report for each `rate_*` value whose
  `date_checked` is empty or more than 12 months old. Reports show these under *Warnings*.
- Every report lists what was *not* checked. Do not remove an item from that list because a value
  was updated; the list describes the model, not the inputs.
- Placeholders are labelled as such in `clause` (for example `2026 placeholder` or `project
  assumption`). A value is a placeholder until its `source` names a real reference and its
  `date_checked` is set.

## Review cadence
- Rates: at least every 12 months, or when the cost index moves materially.
- Hydraulic and structural coefficients: when the cited reference is reissued, and at each
  release.
- The concept-level caveat text (`CAVEAT` in each app) is reviewed once per release.
