//! The bridge `--input` file (TOML). Missing keys take the reference 3-span beam. Command-line
//! flags, if given, are applied on top of the file.

use serde::Deserialize;

use crate::{BridgeInputs, Foundation, SuperType};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    /// slab, beam, box, truss, arch or cable.
    #[serde(rename = "type")]
    pub superstructure: Option<String>,
    pub spans: Option<Vec<f64>>,
    pub skew_deg: Option<f64>,
    pub deck_width_m: Option<f64>,
    pub clearance_m: Option<f64>,
    pub column_width_m: Option<f64>,
    /// piles or pads.
    pub foundation: Option<String>,
    pub pile_length_m: Option<f64>,
}

/// Parse a bridge input file.
pub fn from_toml_str(text: &str) -> Result<BridgeInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

/// Merge the raw values over the reference bridge.
pub fn apply(raw: Raw) -> Result<BridgeInputs, String> {
    let mut b = BridgeInputs::reference_three_span_beam();
    b.name = raw
        .name
        .unwrap_or_else(|| "Custom bridge (input file)".into());
    if let Some(t) = raw.superstructure {
        b.superstructure = SuperType::parse(&t).map_err(|e| e.to_string())?;
    }
    if let Some(spans) = raw.spans {
        b.span_lengths_m = spans;
    }
    if let Some(v) = raw.skew_deg {
        b.skew_deg = v;
    }
    if let Some(v) = raw.deck_width_m {
        b.deck_width_m = v;
    }
    if let Some(v) = raw.clearance_m {
        b.clearance_m = v;
    }
    if let Some(v) = raw.column_width_m {
        b.column_width_m = v;
    }
    if let Some(f) = raw.foundation {
        b.foundation = Foundation::parse(&f).map_err(|e| e.to_string())?;
    }
    if let Some(v) = raw.pile_length_m {
        b.pile_length_m = v;
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_bridge() {
        let mut from_file = from_toml_str(TEMPLATE).unwrap();
        let reference = BridgeInputs::reference_three_span_beam();
        from_file.name = reference.name.clone();
        assert_eq!(from_file, reference);
    }

    #[test]
    fn missing_keys_take_the_reference_values() {
        let b = from_toml_str("deck_width_m = 12.0\n").unwrap();
        assert_eq!(b.deck_width_m, 12.0);
        assert_eq!(b.span_lengths_m, vec![30.0, 40.0, 30.0]);
        assert_eq!(b.name, "Custom bridge (input file)");
    }

    #[test]
    fn bad_values_are_errors_not_defaults() {
        assert!(from_toml_str("type = \"suspension\"\n").is_err());
        assert!(from_toml_str("foundation = \"caissons\"\n").is_err());
        assert!(from_toml_str("deck_widht_m = 12.0\n").is_err());
        assert!(from_toml_str("spans = [\"forty\"]\n").is_err());
    }
}
