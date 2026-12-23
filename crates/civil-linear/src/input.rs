//! Raw linear inputs for input files (TOML). Used by the road and tunnel `--input` files.
//!
//! Each raw type is turned into a model by the same constructors the reference models use, so a
//! file cannot skip the geometry rules (chainage order, minimum PVIs, and so on).

use serde::Deserialize;

use crate::{Alignment, Element, GroundProfile, LinearError, Point, Pvi, VerticalProfile};

/// One element of the alignment. Give `tangent_m`, or `radius_m` with `deflection_deg`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawElement {
    pub tangent_m: Option<f64>,
    pub radius_m: Option<f64>,
    pub deflection_deg: Option<f64>,
}

/// The horizontal alignment: a start point, a heading and its elements in order.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawAlignment {
    #[serde(default)]
    pub start_x_m: f64,
    #[serde(default)]
    pub start_y_m: f64,
    #[serde(default)]
    pub heading_deg: f64,
    pub elements: Vec<RawElement>,
}

/// A point of intersection of the vertical profile.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawPvi {
    pub chainage_m: f64,
    pub elevation_m: f64,
    #[serde(default)]
    pub curve_length_m: f64,
}

/// A point of existing ground or of the tunnel grade line.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawPoint {
    pub chainage_m: f64,
    pub elevation_m: f64,
}

impl RawAlignment {
    pub fn build(&self) -> Result<Alignment, LinearError> {
        let mut elements = Vec::with_capacity(self.elements.len());
        for (i, e) in self.elements.iter().enumerate() {
            elements.push(match (e.tangent_m, e.radius_m, e.deflection_deg) {
                (Some(length_m), None, None) => Element::Tangent { length_m },
                (None, Some(radius_m), Some(deflection_deg)) => Element::Curve {
                    radius_m,
                    deflection_deg,
                },
                _ => {
                    return Err(LinearError::Geometry(format!(
                        "alignment element {}: give tangent_m, or radius_m with deflection_deg",
                        i + 1
                    )))
                }
            });
        }
        Alignment::new(
            Point {
                x_m: self.start_x_m,
                y_m: self.start_y_m,
            },
            self.heading_deg,
            &elements,
        )
    }
}

/// Build a vertical profile from PVIs, in chainage order.
pub fn vertical_profile(pvis: &[RawPvi]) -> Result<VerticalProfile, LinearError> {
    let list: Vec<Pvi> = pvis
        .iter()
        .map(|p| Pvi {
            chainage_m: p.chainage_m,
            elevation_m: p.elevation_m,
            curve_length_m: p.curve_length_m,
        })
        .collect();
    VerticalProfile::new(&list)
}

/// Build a ground profile from points, in chainage order.
pub fn ground_profile(points: &[RawPoint]) -> Result<GroundProfile, LinearError> {
    let list: Vec<(f64, f64)> = points
        .iter()
        .map(|p| (p.chainage_m, p.elevation_m))
        .collect();
    GroundProfile::new(&list)
}
