//! The wharf `--input` file (TOML). Missing keys take the reference wharf. Dimensions in metres.

use serde::Deserialize;

use crate::WharfInputs;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    pub length_m: Option<f64>,
    pub width_m: Option<f64>,
    pub deck_thickness_m: Option<f64>,
    pub pile_spacing_long_m: Option<f64>,
    pub pile_spacing_across_m: Option<f64>,
    pub pile_length_m: Option<f64>,
    pub dredge_depth_m: Option<f64>,
    pub seabed_m: Option<f64>,
}

/// Parse a wharf input file.
pub fn from_toml_str(text: &str) -> Result<WharfInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

/// Merge the raw values over the reference wharf.
pub fn apply(raw: Raw) -> Result<WharfInputs, String> {
    let mut w = WharfInputs::reference();
    w.name = raw
        .name
        .unwrap_or_else(|| "Custom wharf (input file)".into());
    macro_rules! set {
        ($($field:ident),*) => {
            $(if let Some(v) = raw.$field { w.$field = v; })*
        };
    }
    set!(
        length_m,
        width_m,
        deck_thickness_m,
        pile_spacing_long_m,
        pile_spacing_across_m,
        pile_length_m,
        dredge_depth_m,
        seabed_m
    );
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_wharf() {
        let mut from_file = from_toml_str(TEMPLATE).unwrap();
        from_file.name = WharfInputs::reference().name;
        assert_eq!(from_file, WharfInputs::reference());
    }

    #[test]
    fn unknown_keys_are_errors() {
        assert!(from_toml_str("lenght_m = 200.0\n").is_err());
        assert!(from_toml_str("length_m = \"long\"\n").is_err());
    }
}
