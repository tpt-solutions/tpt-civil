# tpt-civil-standards

Standards values with provenance. Each numeric value in a region profile records its unit, its
source, the clause, and the date it was checked. Profiles are loaded from TOML files, so a
region's design values can be reviewed and changed without changing code.

## What it provides

- **`StandardsSet`**: a named set of values plus text metadata. Load one with
  `StandardsSet::from_toml_str` or `read_standards_file(path)`.
- **`Provenanced`**: one value with `value`, `unit`, `source`, `clause` and `date_checked`.
- **Lookups**: `value(key)` returns the number, `provenanced(key)` returns the value with its
  source, `meta_text(key)` returns a metadata string, and `region()` and `currency_label()`
  return the profile's region and currency label.
- **`explain()`**: a text listing of every value the run used, with its source and review date.
  The `--explain` flag of each app prints this.
- **`stale_warnings(set, prefix, today)`**: a warning for each value whose `date_checked` is
  empty or more than 12 months before `today`. Only keys with the given prefix are checked
  (the apps use `rate_`). `today` is passed in, so the check is deterministic.
- **`Date`**: a calendar date parsed from `YYYY-MM-DD`, with `today_utc()` and `add_months()`.

## Profile file format

A profile is a TOML file with a `[meta]` table and one `[values.KEY]` table per value:

```toml
[meta]
name = "nz_road"
region = "NZ"
currency = "NZD"
tax_label = "ex GST"

[values.rate_fill_per_m3]
value = 18.0
unit = "currency/m3"
source = "project assumption"
clause = "2026 placeholder: imported or won fill, placed and compacted"
date_checked = ""
```

An empty `date_checked` means the value has not been reviewed yet. Each app ships two profiles,
`data/reference-nz.toml` (the built-in NZ placeholders) and `data/generic-si.toml`. Both are
checked on every CI run with `civil profile check`. See [docs/regions.md](../../docs/regions.md)
and [docs/standards-update.md](../../docs/standards-update.md).

## Example

```rust
use tpt_civil_standards::StandardsSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string("region.toml")?;
    let set = StandardsSet::from_toml_str(&text)?;
    let fill_rate = set.value("rate_fill_per_m3")?;
    println!("fill: {fill_rate}");
    println!("{}", set.explain());
    Ok(())
}
```

## Testing

    cargo test -p tpt-civil-standards

## Related crates

- [tpt-civil-boq](../tpt-civil-boq) prices quantities using rates from a profile.
- [tpt-civil-cli](../tpt-civil-cli) loads profiles from the `--standards FILE` flag.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
