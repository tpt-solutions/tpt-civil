//! The culvert, weir and dam `--input` file (TOML). Each asset has its own table; missing keys
//! take the reference values for that asset.

use serde::Deserialize;

use crate::culvert;
use crate::dam;
use crate::weir;
use crate::AssetInputs;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    pub culvert: Option<RawCulvert>,
    pub weir: Option<RawWeir>,
    pub dam: Option<RawDam>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCulvert {
    pub flow_m3s: Option<f64>,
    pub length_m: Option<f64>,
    pub slope: Option<f64>,
    pub tailwater_m: Option<f64>,
    pub max_headwater_m: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawWeir {
    pub flow_m3s: Option<f64>,
    pub design_head_m: Option<f64>,
    pub contractions: Option<u8>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawDam {
    pub spillway_length_m: Option<f64>,
    pub contractions: Option<u8>,
    pub design_flood_m3s: Option<f64>,
    pub fsl_m: Option<f64>,
    pub foundation_m: Option<f64>,
    pub crest_length_m: Option<f64>,
}

/// Parse a culvert, weir and dam input file.
pub fn from_toml_str(text: &str) -> Result<AssetInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

/// Merge the raw values over the reference assets.
pub fn apply(raw: Raw) -> Result<AssetInputs, String> {
    let mut a = AssetInputs::reference();
    a.name = raw
        .name
        .unwrap_or_else(|| "Custom culvert, weir and dam (input file)".into());
    if let Some(c) = raw.culvert {
        let t: &mut culvert::Input = &mut a.culvert;
        set_opt(&mut t.flow_m3s, c.flow_m3s);
        set_opt(&mut t.length_m, c.length_m);
        set_opt(&mut t.slope, c.slope);
        set_opt(&mut t.tailwater_m, c.tailwater_m);
        set_opt(&mut t.max_headwater_m, c.max_headwater_m);
    }
    if let Some(w) = raw.weir {
        let t: &mut weir::Input = &mut a.weir;
        set_opt(&mut t.flow_m3s, w.flow_m3s);
        set_opt(&mut t.design_head_m, w.design_head_m);
        set_opt(&mut t.contractions, w.contractions);
    }
    if let Some(d) = raw.dam {
        let t: &mut dam::Input = &mut a.dam;
        set_opt(&mut t.spillway_length_m, d.spillway_length_m);
        set_opt(&mut t.contractions, d.contractions);
        set_opt(&mut t.design_flood_m3s, d.design_flood_m3s);
        set_opt(&mut t.fsl_m, d.fsl_m);
        set_opt(&mut t.foundation_m, d.foundation_m);
        set_opt(&mut t.crest_length_m, d.crest_length_m);
    }
    Ok(a)
}

fn set_opt<T>(target: &mut T, value: Option<T>) {
    if let Some(v) = value {
        *target = v;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_assets() {
        let mut from_file = from_toml_str(TEMPLATE).unwrap();
        from_file.name = AssetInputs::reference().name;
        assert_eq!(from_file, AssetInputs::reference());
    }

    #[test]
    fn one_table_can_change_without_the_others() {
        let a = from_toml_str("[weir]\ndesign_head_m = 2.0\n").unwrap();
        assert_eq!(a.weir.design_head_m, 2.0);
        assert_eq!(a.weir.flow_m3s, AssetInputs::reference().weir.flow_m3s);
        assert_eq!(a.culvert, AssetInputs::reference().culvert);
    }

    #[test]
    fn unknown_keys_are_errors() {
        assert!(from_toml_str("[culvert]\nflow = 2.0\n").is_err());
        assert!(from_toml_str("[bridge]\nspans = 3\n").is_err());
    }
}
