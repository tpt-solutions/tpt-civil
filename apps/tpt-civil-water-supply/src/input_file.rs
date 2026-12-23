//! The water supply `--input` file (TOML). Missing keys take the reference network. The `nodes`,
//! `links`, `demands` and `pump_curves` lists, if given, replace the reference lists as a whole.

use serde::Deserialize;
use tpt_civil_network::{Link, Node};

use crate::{Demand, PumpCurve, WaterInputs};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raw {
    pub name: Option<String>,
    pub reservoir_twl_m: Option<f64>,
    /// Node at which a pump station lifts water to everything downstream of it.
    pub pump_at: Option<String>,
    pub nodes: Option<Vec<RawNode>>,
    pub links: Option<Vec<RawLink>>,
    pub demands: Option<Vec<RawDemand>>,
    pub pump_curves: Option<Vec<RawPumpCurve>>,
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
pub struct RawDemand {
    pub node: String,
    /// Average-day demand, L/s.
    pub avg_lps: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawPumpCurve {
    pub name: String,
    /// Points of [flow m3/s, head m], flow strictly increasing.
    pub points: Vec<[f64; 2]>,
}

/// Parse a water supply input file.
pub fn from_toml_str(text: &str) -> Result<WaterInputs, String> {
    apply(tpt_civil_cli::parse_toml(text)?)
}

/// Merge the raw values over the reference network.
pub fn apply(raw: Raw) -> Result<WaterInputs, String> {
    let mut w = WaterInputs::reference();
    w.name = raw
        .name
        .unwrap_or_else(|| "Custom water supply network (input file)".into());
    if let Some(v) = raw.reservoir_twl_m {
        w.reservoir_twl_m = v;
    }
    if let Some(p) = raw.pump_at {
        w.pump_at = Some(p);
    }
    if let Some(nodes) = raw.nodes {
        w.nodes = nodes
            .into_iter()
            .map(|n| Node {
                id: n.id,
                ground_m: n.ground_m,
                invert_m: n.invert_m,
            })
            .collect();
    }
    if let Some(links) = raw.links {
        w.links = links
            .into_iter()
            .map(|l| Link {
                id: l.id,
                from: l.from,
                to: l.to,
                length_m: l.length_m,
            })
            .collect();
    }
    if let Some(demands) = raw.demands {
        w.demands = demands
            .into_iter()
            .map(|d| Demand {
                node: d.node,
                avg_lps: d.avg_lps,
            })
            .collect();
    }
    if let Some(curves) = raw.pump_curves {
        w.pump_curves = curves
            .into_iter()
            .map(|c| PumpCurve {
                name: c.name,
                points: c.points.into_iter().map(|p| (p[0], p[1])).collect(),
            })
            .collect();
    }
    Ok(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEMPLATE: &str = include_str!("../data/input-template.toml");

    #[test]
    fn the_template_reproduces_the_reference_network() {
        let mut from_file = from_toml_str(TEMPLATE).unwrap();
        from_file.name = WaterInputs::reference().name;
        assert_eq!(from_file, WaterInputs::reference());
    }

    #[test]
    fn a_bad_pump_point_is_an_error() {
        assert!(from_toml_str("[[pump_curves]]\nname = \"x\"\npoints = [[0.0]]\n").is_err());
    }
}
