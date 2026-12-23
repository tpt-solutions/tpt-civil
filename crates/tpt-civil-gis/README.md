# tpt-civil-gis

A site-data adapter. It reads survey and chainage files that the user has already exported from
GIS or survey software, and turns them into the chainage and elevation lists that the models use.

This crate parses text. It makes no network calls and transforms no coordinates. The coordinate
reference system is the user's responsibility. It is recorded as a label only.

## What it provides

- **`read_chainage_profile(text)`**: `chainage,elevation` rows, with an optional header line and
  `#` comments. Chainage must increase strictly.
- **`survey_to_chainage_profile(text)`**: `x,y,z` survey points in order along a line. It returns
  chainage as the cumulative horizontal distance from the first point, with the elevation.
- **`read_survey(text)`**: `x,y,z` points, as `Xyz` values, without conversion.
- **`extent(points)`**: the axis-aligned bounds of the points, `(min x, min y, max x, max y)`.
- **`SiteContext`**: the site's name and two free-text labels, for the coordinate system
  (`crs_label`, for example `NZTM2000 (EPSG:2193)`) and the vertical datum (`datum_label`). The
  labels are printed in reports. They are not used in any calculation.
- **`GisError`**: `Columns` for a row with the wrong number of values, `NotNumber` (with the line
  number), and `NotIncreasing` when chainage does not increase.

Parsing skips blank lines and `#` comments, and accepts one non-numeric header line at the top.
Errors give the line number.

## Using it

The tunnel app uses this crate for its site line, through the `--ground FILE` and `--survey FILE`
flags. Sample files are in [examples/site/](../../examples/site/).

    [dependencies]
    tpt-civil-gis = { path = "../../crates/tpt-civil-gis" }

The library name is `tpt_civil_gis`.

## Testing

    cargo test -p tpt-civil-gis

## Related crates

- [apps/tpt-civil-tunnel](../../apps/tpt-civil-tunnel) uses this crate for its site line.
- [tpt-civil-linear](../tpt-civil-linear) holds the ground profile that the data becomes.

## Licence

No licence file has been added to the repository yet (see [TODO.md](../../TODO.md)).

See [CHANGELOG.md](CHANGELOG.md) for the history of this crate.
