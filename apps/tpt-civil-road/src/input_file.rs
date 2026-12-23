//! The road `--input` file (TOML). Missing keys take the reference 2 km road. A list given in
//! the file (alignment elements, vertical PVIs, ground points, templates) replaces the reference
//! list as a whole. The same cross-checks as the model apply (lengths agree, ground covers the
//! profile).

use serde::Deserialize;
use tpt_civil_linear::input::{ground_profile, vertical_profile, RawAlignment, RawPoint, RawPvi};
use tpt_civil_linear::SectionTemplate;
use tpt_civil_linear::TemplateSchedule;
use tpt_civil_pavement::Layers;

use crate::RoadInputs;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    /// Earthworks interval, m.
    pub interval_m: Option<f64>,
    pub alignment: Option<RawAlignment>,
    pub vertical: Option<Vec<RawPvi>>,
    pub ground: Option<Vec<RawPoint>>,
    pub templates: Option<Vec<RawTemplate>>,
    pub layers: Option<RawLayers>,
}

/// A cross-section template from chainage `from_m` onward.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawTemplate {
    pub from_m: f64,
    pub lanes: u32,
    pub lane_width_m: f64,
    pub shoulder_m: f64,
    pub cut_batter_h_per_v: f64,
    pub fill_batter_h_per_v: f64,
}

/// Pavement layer thicknesses, mm.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawLayers {
    pub asphalt_mm: Option<f64>,
    pub base_mm: Option<f64>,
    pub subbase_mm: Option<f64>,
}

/// Parse a road input file.
pub fn from_toml_str(text: &str) -> Result<RoadInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

fn s<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Merge the raw values over the reference road, then run the model's cross-checks.
pub fn apply(raw: Raw) -> Result<RoadInputs, String> {
    let reference = RoadInputs::reference_rural_2km().map_err(s)?;
    let name = raw
        .name
        .unwrap_or_else(|| "Custom rural road (input file)".into());
    let alignment = match raw.alignment {
        Some(a) => a.build().map_err(s)?,
        None => reference.alignment.clone(),
    };
    let profile = match raw.vertical {
        Some(v) => vertical_profile(&v).map_err(s)?,
        None => reference.profile.clone(),
    };
    let ground = match raw.ground {
        Some(g) => ground_profile(&g).map_err(s)?,
        None => reference.ground.clone(),
    };
    let templates = match raw.templates {
        Some(list) => {
            let segments = list
                .iter()
                .map(|t| {
                    Ok((
                        t.from_m,
                        SectionTemplate::new(
                            t.lanes,
                            t.lane_width_m,
                            t.shoulder_m,
                            t.cut_batter_h_per_v,
                            t.fill_batter_h_per_v,
                        )
                        .map_err(s)?,
                    ))
                })
                .collect::<Result<Vec<_>, String>>()?;
            TemplateSchedule::new(&segments).map_err(s)?
        }
        None => reference.templates.clone(),
    };
    let layers = match raw.layers {
        Some(l) => Layers::new(
            l.asphalt_mm.unwrap_or(reference.layers.asphalt_mm),
            l.base_mm.unwrap_or(reference.layers.base_mm),
            l.subbase_mm.unwrap_or(reference.layers.subbase_mm),
        )
        .map_err(s)?,
        None => reference.layers,
    };
    let interval = raw.interval_m.unwrap_or(reference.interval_m);
    RoadInputs::new(
        &name, alignment, profile, ground, templates, layers, interval,
    )
    .map_err(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_road() {
        let from_file = from_toml_str(TEMPLATE).unwrap();
        let reference = RoadInputs::reference_rural_2km().unwrap();
        assert_eq!(from_file.alignment, reference.alignment);
        assert_eq!(from_file.profile, reference.profile);
        assert_eq!(from_file.ground, reference.ground);
        assert_eq!(from_file.templates, reference.templates);
        assert_eq!(from_file.layers, reference.layers);
        assert_eq!(from_file.interval_m, reference.interval_m);
    }

    #[test]
    fn lengths_that_disagree_are_rejected() {
        // Shorten the last tangent by 100 m: the alignment no longer matches the profile.
        let text = TEMPLATE.replace("tangent_m = 1090.5605", "tangent_m = 990.5605");
        let err = from_toml_str(&text).unwrap_err();
        assert!(err.contains("differ"), "{err}");
    }

    #[test]
    fn an_element_needs_one_shape() {
        let text = "[alignment]\nelements = [{ tangent_m = 100.0, radius_m = 5.0 }]\n";
        assert!(from_toml_str(text).is_err());
    }
}
