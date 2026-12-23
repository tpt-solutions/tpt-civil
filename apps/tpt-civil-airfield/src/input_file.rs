//! The airfield `--input` file (TOML). Missing keys take the reference airfield. The surfaces
//! list, if given, replaces the reference list.

use serde::Deserialize;

use crate::{AirfieldInputs, Surface};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    pub surfaces: Option<Vec<Surface>>,
}

/// Parse an airfield input file.
pub fn from_toml_str(text: &str) -> Result<AirfieldInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

/// Merge the raw values over the reference airfield.
pub fn apply(raw: Raw) -> Result<AirfieldInputs, String> {
    let mut a = AirfieldInputs::reference();
    a.name = raw
        .name
        .unwrap_or_else(|| "Custom airfield pavement (input file)".into());
    if let Some(surfaces) = raw.surfaces {
        a.surfaces = surfaces;
    }
    Ok(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_airfield() {
        let mut from_file = from_toml_str(TEMPLATE).unwrap();
        from_file.name = AirfieldInputs::reference().name;
        assert_eq!(from_file, AirfieldInputs::reference());
    }

    #[test]
    fn a_surface_list_replaces_the_reference_list() {
        let a = from_toml_str(
            "[[surfaces]]\nname = \"Apron\"\nlength_m = 300.0\nwidth_m = 60.0\nclass = \"medium\"\n",
        )
        .unwrap();
        assert_eq!(a.surfaces.len(), 1);
        assert_eq!(a.surfaces[0].name, "Apron");
    }

    #[test]
    fn unknown_keys_are_errors() {
        assert!(from_toml_str("[[surfaces]]\nname = \"A\"\nlength = 1.0\n").is_err());
    }
}
