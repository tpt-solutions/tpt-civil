//! Site-data adapter (spec cross-cutting item, optional). Reads survey files that the user has
//! already exported from GIS or survey software, and turns them into the chainage and elevation
//! lists the models use. Pure parsing: no network access, no coordinate transformation. The
//! coordinate reference system is the user's responsibility and is recorded as a label only.

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum GisError {
    #[error("line {line}: expected {expected} numeric columns; got '{text}'")]
    Columns {
        line: usize,
        expected: usize,
        text: String,
    },
    #[error("line {line}: '{value}' is not a finite number")]
    NotNumber { line: usize, value: String },
    #[error("line {line}: chainage must increase; {value} m follows {previous} m")]
    NotIncreasing {
        line: usize,
        previous: f64,
        value: f64,
    },
    #[error("need at least two points; found {0}")]
    TooFew(usize),
}

/// A survey point in the user's coordinate system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xyz {
    pub x_m: f64,
    pub y_m: f64,
    pub z_m: f64,
}

/// Where the data came from, recorded so reports can state it.
#[derive(Debug, Clone, PartialEq)]
pub struct SiteContext {
    pub name: String,
    /// Free text, e.g. "NZTM2000 (EPSG:2193)". Not used in calculations.
    pub crs_label: String,
    /// Free text, e.g. "Mean sea level (Moturiki)". Not used in calculations.
    pub datum_label: String,
}

/// Parse `chainage,elevation` rows (header line optional, `#` starts a comment). Chainage must
/// increase strictly.
pub fn read_chainage_profile(text: &str) -> Result<Vec<(f64, f64)>, GisError> {
    let rows = numeric_rows(text, 2)?;
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(rows.len());
    for (line, v) in rows {
        if let Some(&(prev, _)) = out.last() {
            if v[0] <= prev {
                return Err(GisError::NotIncreasing {
                    line,
                    previous: prev,
                    value: v[0],
                });
            }
        }
        out.push((v[0], v[1]));
    }
    if out.len() < 2 {
        return Err(GisError::TooFew(out.len()));
    }
    Ok(out)
}

/// Parse `x,y,z` survey points in order along the line and convert them to a chainage profile.
/// Chainage is the cumulative horizontal distance from the first point.
pub fn survey_to_chainage_profile(text: &str) -> Result<Vec<(f64, f64)>, GisError> {
    let pts = read_survey(text)?;
    let mut chainage = 0.0;
    let mut out = Vec::with_capacity(pts.len());
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            let q = pts[i - 1];
            chainage += ((p.x_m - q.x_m).powi(2) + (p.y_m - q.y_m).powi(2)).sqrt();
        }
        out.push((chainage, p.z_m));
    }
    Ok(out)
}

/// Parse `x,y,z` survey points.
pub fn read_survey(text: &str) -> Result<Vec<Xyz>, GisError> {
    let rows = numeric_rows(text, 3)?;
    if rows.len() < 2 {
        return Err(GisError::TooFew(rows.len()));
    }
    Ok(rows
        .into_iter()
        .map(|(_, v)| Xyz {
            x_m: v[0],
            y_m: v[1],
            z_m: v[2],
        })
        .collect())
}

/// Axis-aligned extent of survey points: (min x, min y, max x, max y).
pub fn extent(points: &[Xyz]) -> Option<(f64, f64, f64, f64)> {
    let first = points.first()?;
    Some(points.iter().fold(
        (first.x_m, first.y_m, first.x_m, first.y_m),
        |(x0, y0, x1, y1), p| (x0.min(p.x_m), y0.min(p.y_m), x1.max(p.x_m), y1.max(p.y_m)),
    ))
}

/// Parse CSV rows of `columns` numbers. Skips blank lines, `#` comments and one non-numeric
/// header line at the top. Returns (1-based line number, values).
fn numeric_rows(text: &str, columns: usize) -> Result<Vec<(usize, Vec<f64>)>, GisError> {
    let mut rows = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let line = idx + 1;
        let t = raw.split('#').next().unwrap_or("").trim();
        if t.is_empty() {
            continue;
        }
        let cells: Vec<&str> = t.split(',').map(str::trim).collect();
        let parsed: Result<Vec<f64>, _> = cells.iter().map(|c| c.parse::<f64>()).collect();
        match parsed {
            Ok(v) if v.len() == columns => {
                if let Some(bad) = v.iter().find(|x| !x.is_finite()) {
                    return Err(GisError::NotNumber {
                        line,
                        value: bad.to_string(),
                    });
                }
                rows.push((line, v));
            }
            Ok(_) => {
                return Err(GisError::Columns {
                    line,
                    expected: columns,
                    text: t.to_string(),
                })
            }
            // A non-numeric first row is a header; anything later is an error.
            Err(_) if rows.is_empty() && cells.len() == columns => continue,
            Err(_) => {
                return Err(GisError::NotNumber {
                    line,
                    value: t.to_string(),
                })
            }
        }
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chainage_profile_with_header_and_comments() {
        let text = "chainage_m,elevation_m\n# survey 2026\n0, 50.0\n100, 52.5 # crest\n";
        let p = read_chainage_profile(text).unwrap();
        assert_eq!(p, vec![(0.0, 50.0), (100.0, 52.5)]);
    }

    #[test]
    fn rejects_non_increasing_chainage_and_bad_numbers() {
        assert!(matches!(
            read_chainage_profile("0,1\n10,2\n10,3\n"),
            Err(GisError::NotIncreasing { line: 3, .. })
        ));
        assert!(matches!(
            read_chainage_profile("0,1\n10,abc\n"),
            Err(GisError::NotNumber { line: 2, .. })
        ));
        assert!(matches!(
            read_chainage_profile("0,1\n10,NaN\n"),
            Err(GisError::NotNumber { .. })
        ));
        assert!(matches!(
            read_chainage_profile("0,1,9\n10,2\n"),
            Err(GisError::Columns {
                line: 1,
                expected: 2,
                ..
            })
        ));
        assert!(matches!(
            read_chainage_profile("0,1\n"),
            Err(GisError::TooFew(1))
        ));
    }

    #[test]
    fn survey_converts_to_chainage_by_horizontal_distance() {
        // 3-4-5 triangle legs: (0,0) to (3,4) is 5 m; then 6 m east.
        let text = "x,y,z\n0,0,10\n3,4,11\n9,4,12\n";
        let p = survey_to_chainage_profile(text).unwrap();
        assert_eq!(p.len(), 3);
        assert!((p[1].0 - 5.0).abs() < 1e-12);
        assert!((p[2].0 - 11.0).abs() < 1e-12);
        assert_eq!(p[2].1, 12.0);
    }

    #[test]
    fn extent_is_the_bounding_box() {
        let pts = read_survey("0,0,1\n5,-2,1\n3,7,1\n").unwrap();
        assert_eq!(extent(&pts), Some((0.0, -2.0, 5.0, 7.0)));
        assert_eq!(extent(&[]), None);
    }
}
