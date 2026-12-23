//! The tunnel `--input` file (TOML). Missing keys take the reference 1.1 km tunnel. The
//! `--ground` and `--survey` command-line options still replace the ground after this file.

use serde::Deserialize;
use tpt_civil_linear::input::{ground_profile, vertical_profile, RawAlignment, RawPoint, RawPvi};

use crate::{Shape, TunnelInputs};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    /// Chainage step for quantities, m.
    pub interval_m: Option<f64>,
    pub alignment: Option<RawAlignment>,
    /// Tunnel axis (grade line) PVIs.
    pub grade: Option<Vec<RawPvi>>,
    /// Existing ground points.
    pub ground: Option<Vec<RawPoint>>,
    pub shape: Option<RawShape>,
}

/// The cross-section: `type = "circular"` with diameter_m, or `type = "horseshoe"` with width_m
/// and height_m.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawShape {
    #[serde(rename = "type")]
    pub kind: String,
    pub diameter_m: Option<f64>,
    pub width_m: Option<f64>,
    pub height_m: Option<f64>,
}

/// Parse a tunnel input file.
pub fn from_toml_str(text: &str) -> Result<TunnelInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

fn s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Merge the raw values over the reference tunnel, then check the lengths agree.
pub fn apply(raw: Raw) -> Result<TunnelInputs, String> {
    let reference = TunnelInputs::reference().map_err(s)?;
    let alignment = match raw.alignment {
        Some(a) => a.build().map_err(s)?,
        None => reference.alignment.clone(),
    };
    let grade = match raw.grade {
        Some(g) => vertical_profile(&g).map_err(s)?,
        None => reference.grade.clone(),
    };
    let ground = match raw.ground {
        Some(g) => ground_profile(&g).map_err(s)?,
        None => reference.ground.clone(),
    };
    let shape = match raw.shape {
        None => reference.shape,
        Some(sh) => match sh.kind.as_str() {
            "circular" => Shape::Circular {
                diameter_m: sh
                    .diameter_m
                    .ok_or("shape type circular needs diameter_m")?,
            },
            "horseshoe" => Shape::Horseshoe {
                width_m: sh.width_m.ok_or("shape type horseshoe needs width_m")?,
                height_m: sh.height_m.ok_or("shape type horseshoe needs height_m")?,
            },
            other => {
                return Err(format!(
                    "shape type '{other}' is not known; use circular or horseshoe"
                ))
            }
        },
    };
    let t = TunnelInputs {
        name: raw
            .name
            .unwrap_or_else(|| "Custom tunnel (input file)".into()),
        alignment,
        grade,
        ground,
        shape,
        interval_m: raw.interval_m.unwrap_or(reference.interval_m),
    };
    // The same length rules as the road: the grade line must cover the alignment.
    let diff = (t.alignment.length_m() - t.grade.end_chainage_m()).abs();
    if t.grade.start_chainage_m() != 0.0 || diff > 0.5 {
        return Err(format!(
            "grade line runs {:.2} m but the alignment is {:.2} m; they must match (within 0.5 m) and start at 0",
            t.grade.end_chainage_m(),
            t.alignment.length_m()
        ));
    }
    if t.ground.start_chainage_m() > 0.0 || t.ground.end_chainage_m() < t.grade.end_chainage_m() {
        return Err("existing ground must cover the whole tunnel length".into());
    }
    Ok(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_tunnel() {
        let from_file = from_toml_str(TEMPLATE).unwrap();
        let reference = TunnelInputs::reference().unwrap();
        assert_eq!(from_file.alignment, reference.alignment);
        assert_eq!(from_file.grade, reference.grade);
        assert_eq!(from_file.ground, reference.ground);
        assert_eq!(from_file.shape, reference.shape);
        assert_eq!(from_file.interval_m, reference.interval_m);
    }

    #[test]
    fn unknown_shape_is_an_error() {
        assert!(from_toml_str("[shape]\ntype = \"square\"\n").is_err());
        assert!(from_toml_str("[shape]\ntype = \"circular\"\n").is_err());
    }
}
