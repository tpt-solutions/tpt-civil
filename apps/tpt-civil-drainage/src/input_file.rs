//! The stormwater `--input` file (TOML). Missing keys take the reference network. The `nodes`,
//! `links` and `catchments` lists, if given, replace the reference lists as a whole.

use serde::Deserialize;
use tpt_civil_network::{Link, Node};

use crate::{Catchment, DrainageInputs};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    pub detention: Option<bool>,
    pub nodes: Option<Vec<RawNode>>,
    pub links: Option<Vec<RawLink>>,
    pub catchments: Option<Vec<RawCatchment>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawNode {
    pub id: String,
    pub ground_m: f64,
    pub invert_m: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawLink {
    pub id: String,
    pub from: String,
    pub to: String,
    pub length_m: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawCatchment {
    pub node: String,
    pub area_ha: f64,
    pub c: f64,
}

/// Parse a stormwater input file.
pub fn from_toml_str(text: &str) -> Result<DrainageInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

/// Merge the raw values over the reference network.
pub fn apply(raw: Raw) -> Result<DrainageInputs, String> {
    let mut d = DrainageInputs::reference();
    d.name = raw
        .name
        .unwrap_or_else(|| "Custom stormwater network (input file)".into());
    if let Some(v) = raw.detention {
        d.detention = v;
    }
    if let Some(nodes) = raw.nodes {
        d.nodes = nodes
            .into_iter()
            .map(|n| Node {
                id: n.id,
                ground_m: n.ground_m,
                invert_m: n.invert_m,
            })
            .collect();
    }
    if let Some(links) = raw.links {
        d.links = links
            .into_iter()
            .map(|l| Link {
                id: l.id,
                from: l.from,
                to: l.to,
                length_m: l.length_m,
            })
            .collect();
    }
    if let Some(catchments) = raw.catchments {
        d.catchments = catchments
            .into_iter()
            .map(|c| Catchment {
                node: c.node,
                area_ha: c.area_ha,
                c: c.c,
            })
            .collect();
    }
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_network() {
        let mut from_file = from_toml_str(TEMPLATE).unwrap();
        from_file.name = DrainageInputs::reference().name;
        assert_eq!(from_file, DrainageInputs::reference());
    }

    #[test]
    fn unknown_keys_and_missing_fields_are_errors() {
        assert!(from_toml_str("[[nodes]]\nid = \"A\"\nground_m = 1.0\n").is_err());
        assert!(
            from_toml_str("[[links]]\nid = \"A\"\nfrom = \"A\"\nto = \"B\"\nlength = 1\n").is_err()
        );
    }
}
