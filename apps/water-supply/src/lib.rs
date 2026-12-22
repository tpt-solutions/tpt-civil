//! Concept-level water supply (spec Phase 4): a distribution tree fed from a reservoir, pipes sized
//! by Hazen-Williams headloss with velocity and gradient limits, a pump where the downstream
//! pressure deficit needs one, reservoir storage, and an indicative BOQ.
//!
//! Simplifications (listed in every report): one peak factor for all nodes; one Hazen-Williams C
//! for all pipe; pump head equals the largest deficit below it (no pump curve, no pressure
//! management); no fire flow; no pressure transients. Concept level only.

use std::collections::BTreeMap;

use civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use civil_core::validate::check_range;
use civil_core::ValidationError;
use civil_network::hydraulics::{
    hazen_williams_gradient, hazen_williams_headloss_m, hazen_williams_velocity_ms,
    smallest_water_main_for,
};
use civil_network::tree::Tree;
use civil_network::{Link, NetworkError, Node};
use civil_standards::{stale_warnings, Date, StandardsError, StandardsSet};
use serde_json::{json, Value};
use thiserror::Error;

pub const REFERENCE_NZ_TOML: &str = include_str!("../data/reference-nz.toml");

/// Reference profile: built-in NZ placeholder values with provenance. Not a design basis.
pub fn reference_standards() -> Result<StandardsSet, StandardsError> {
    StandardsSet::from_toml_str(REFERENCE_NZ_TOML)
}

/// Standards for this app: the region profile at `path` when given, else the reference profile.
pub fn standards_from(path: Option<&std::path::Path>) -> Result<StandardsSet, StandardsError> {
    match path {
        Some(p) => civil_standards::read_standards_file(p),
        None => reference_standards(),
    }
}

/// Standard water main sizes, mm, ascending. Each has a rate key in the standards file.
pub const CATALOGUE_MM: [u32; 8] = [100, 150, 200, 250, 300, 375, 450, 600];
const RATE_KEYS: [&str; 8] = [
    "rate_water_main_nzd_per_m_100",
    "rate_water_main_nzd_per_m_150",
    "rate_water_main_nzd_per_m_200",
    "rate_water_main_nzd_per_m_250",
    "rate_water_main_nzd_per_m_300",
    "rate_water_main_nzd_per_m_375",
    "rate_water_main_nzd_per_m_450",
    "rate_water_main_nzd_per_m_600",
];

/// Hydraulic power constant: ρ·g with ρ = 1000 kg/m³ gives 9.81 kW per (m³/s · m).
const RHO_G_KW_PER_M3S_M: f64 = 9.81;
const SECONDS_PER_DAY: f64 = 86_400.0;

pub const NOT_CHECKED: [&str; 9] = [
    "Demand: average-day demand per node is a placeholder input; no population or diurnal pattern",
    "Peak factor, fire flow and firefighting storage",
    "Pipe material, pressure class, bedding and cover loads",
    "Water hammer, surge and pump start-up transients",
    "Pump curve, pump selection, NPSH, duty point and pump station hydraulics",
    "Pressure management, valves, air valves, hydrants and scour",
    "Water quality, chlorine decay and reservoir mixing",
    "Reservoir siting, geotechnical design, roof and overflow",
    "Consents and land requirements",
];

pub const CAVEAT: &str =
    "Concept-level water supply estimate for option comparison and cost planning. \
Not a design. Demands, pressure limits and rates are placeholders, Hazen-Williams C is one \
value for all pipe, and pump head is the largest downstream deficit. A qualified engineer must \
check hydraulics, pressures and every quantity before use.";

#[derive(Debug, Error)]
pub enum WaterError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error("pipe '{link}' carries {flow_m3s:.4} m3/s and no standard size meets the velocity and gradient limits")]
    NoCatalogueSize { link: String, flow_m3s: f64 },
    #[error("node '{0}' is not in the network")]
    UnknownNode(String),
    #[error("the pump cannot sit at the reservoir (source) node")]
    PumpAtSource,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Demand {
    pub node: String,
    /// Average-day demand at the node, L/s.
    pub avg_lps: f64,
}

/// Everything that defines the water system. The single root of `nodes`/`links` is the reservoir.
#[derive(Debug, Clone, PartialEq)]
pub struct WaterInputs {
    pub name: String,
    /// Top water level of the reservoir, m.
    pub reservoir_twl_m: f64,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub demands: Vec<Demand>,
    /// Node at which a pump station lifts water to everything downstream of it.
    pub pump_at: Option<String>,
}

impl WaterInputs {
    /// Reference network: a reservoir, a pump station at J1, three demand nodes and one hill
    /// node that needs the pump. Synthetic.
    pub fn reference() -> Self {
        let node = |id: &str, ground: f64| Node {
            id: id.into(),
            ground_m: ground,
            invert_m: ground - 1.2,
        };
        let link = |id: &str, from: &str, to: &str, len: f64| Link {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            length_m: len,
        };
        let demand = |node: &str, avg_lps: f64| Demand {
            node: node.into(),
            avg_lps,
        };
        WaterInputs {
            name: "Reference water supply network (synthetic)".into(),
            reservoir_twl_m: 90.0,
            nodes: vec![
                node("R", 70.0),
                node("J1", 66.0),
                node("N1", 60.0),
                node("N2", 58.0),
                node("N3", 62.0),
                node("H1", 85.0),
            ],
            links: vec![
                link("R-J1", "R", "J1", 300.0),
                link("J1-N1", "J1", "N1", 400.0),
                link("J1-N2", "J1", "N2", 350.0),
                link("N1-N3", "N1", "N3", 200.0),
                link("J1-H1", "J1", "H1", 600.0),
            ],
            demands: vec![
                demand("N1", 5.0),
                demand("N2", 4.0),
                demand("N3", 3.0),
                demand("H1", 2.0),
            ],
            pump_at: Some("J1".into()),
        }
    }

    pub fn validate(&self) -> Result<(), WaterError> {
        check_range("reservoir_twl_m", self.reservoir_twl_m, -100.0, 3000.0)?;
        for d in &self.demands {
            check_range("avg_lps", d.avg_lps, 0.0, 1.0e5)?;
        }
        Ok(())
    }
}

/// Typed standards for the water model.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub peak_factor: f64,
    pub hazen_williams_c: f64,
    pub max_velocity_ms: f64,
    /// m of headloss per m of pipe.
    pub max_gradient_m_per_m: f64,
    pub min_pressure_m: f64,
    pub max_pressure_m: f64,
    pub pump_efficiency: f64,
    pub storage_days: f64,
    pub trench_width_allowance_m: f64,
    pub rates: BTreeMap<String, f64>,
}

impl Std {
    pub fn from_set(set: &StandardsSet) -> Result<Self, StandardsError> {
        let rates = set
            .values
            .keys()
            .filter(|k| k.starts_with("rate_"))
            .map(|k| Ok((k.clone(), set.value(k)?)))
            .collect::<Result<_, StandardsError>>()?;
        Ok(Std {
            currency_label: set.currency_label(),
            peak_factor: set.value("peak_factor")?,
            hazen_williams_c: set.value("hazen_williams_c")?,
            max_velocity_ms: set.value("max_velocity_ms")?,
            max_gradient_m_per_m: set.value("max_gradient_m_per_km")? / 1000.0,
            min_pressure_m: set.value("min_pressure_m")?,
            max_pressure_m: set.value("max_pressure_m")?,
            pump_efficiency: set.value("pump_efficiency")?,
            storage_days: set.value("storage_days")?,
            trench_width_allowance_m: set.value("trench_width_allowance_m")?,
            rates,
        })
    }
}

impl RateCatalogue for Std {
    fn currency_label(&self) -> String {
        self.currency_label.clone()
    }

    fn unit_rate(&self, key: &str) -> Option<f64> {
        self.rates.get(key).copied()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PipeDesign {
    pub id: String,
    pub from: String,
    pub to: String,
    pub length_m: f64,
    pub peak_flow_m3s: f64,
    pub dn_mm: u32,
    pub diameter_m: f64,
    pub velocity_ms: f64,
    pub headloss_m: f64,
    pub gradient_m_per_km: f64,
    pub trench_m3: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeResult {
    pub id: String,
    pub ground_m: f64,
    pub avg_lps: f64,
    pub peak_lps: f64,
    pub hgl_m: f64,
    pub pressure_m: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PumpDesign {
    pub node: String,
    /// Head added at the pump station, m. Equal to the largest deficit below it.
    pub head_m: f64,
    /// Peak flow lifted: everything downstream of the pump, m³/s.
    pub flow_m3s: f64,
    pub power_kw: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub pipes: Vec<PipeDesign>,
    pub nodes: Vec<NodeResult>,
    pub source: String,
    pub reservoir_twl_m: f64,
    pub total_avg_lps: f64,
    pub total_peak_lps: f64,
    pub reservoir_volume_m3: f64,
    pub pump: Option<PumpDesign>,
    pub warnings: Vec<String>,
}

/// Size and check the distribution tree. Each pipe takes the smallest standard size whose peak
/// velocity and headloss gradient are within limits. The HGL starts at the reservoir TWL and
/// falls by pipe headloss. A pump at a node adds the head needed to lift every node below it to
/// the minimum pressure.
pub fn design(inputs: &WaterInputs, std: &Std) -> Result<Design, WaterError> {
    inputs.validate()?;
    let tree = Tree::new(inputs.nodes.clone(), inputs.links.clone())?;
    let nodes = tree.nodes();
    let n = nodes.len();
    let index = |id: &str| -> Result<usize, WaterError> {
        nodes
            .iter()
            .position(|x| x.id == id)
            .ok_or_else(|| WaterError::UnknownNode(id.to_string()))
    };

    let mut avg = vec![0.0; n];
    for d in &inputs.demands {
        avg[index(&d.node)?] += d.avg_lps / 1000.0;
    }
    let peak: Vec<f64> = avg.iter().map(|q| q * std.peak_factor).collect();
    let sub_avg = tree.subtree_sum(&avg);
    let sub_peak = tree.subtree_sum(&peak);

    let root = tree.root();
    let pump = match &inputs.pump_at {
        Some(id) => {
            let p = index(id)?;
            if p == root {
                return Err(WaterError::PumpAtSource);
            }
            Some(p)
        }
        None => None,
    };

    let catalogue_m: Vec<f64> = CATALOGUE_MM.iter().map(|&mm| mm as f64 / 1000.0).collect();
    let mut headloss = vec![0.0; tree.links().len()];
    let mut pipe_by_link: Vec<Option<PipeDesign>> = vec![None; tree.links().len()];
    for &node in tree.order() {
        let Some(li) = tree.feed(node) else { continue };
        let (from, to) = tree.ends(li);
        let link = &tree.links()[li];
        let flow = sub_peak[to];
        let c = std.hazen_williams_c;
        let d = smallest_water_main_for(
            flow,
            c,
            std.max_velocity_ms,
            std.max_gradient_m_per_m,
            &catalogue_m,
        )?
        .ok_or_else(|| WaterError::NoCatalogueSize {
            link: link.id.clone(),
            flow_m3s: flow,
        })?;
        let h = hazen_williams_headloss_m(flow, link.length_m, d, c)?;
        headloss[li] = h;
        let (up, down) = (&nodes[from], &nodes[to]);
        let depth = ((up.ground_m - up.invert_m) + (down.ground_m - down.invert_m)) / 2.0;
        pipe_by_link[li] = Some(PipeDesign {
            id: link.id.clone(),
            from: up.id.clone(),
            to: down.id.clone(),
            length_m: link.length_m,
            peak_flow_m3s: flow,
            dn_mm: (d * 1000.0).round() as u32,
            diameter_m: d,
            velocity_ms: hazen_williams_velocity_ms(flow, d)?,
            headloss_m: h,
            gradient_m_per_km: hazen_williams_gradient(flow, d, c)? * 1000.0,
            trench_m3: link.length_m * (d + std.trench_width_allowance_m) * depth,
        });
    }

    // HGL without the pump, parents before children (tree order is root first).
    let mut hgl0 = vec![0.0; n];
    hgl0[root] = inputs.reservoir_twl_m;
    for &node in tree.order() {
        if let Some(li) = tree.feed(node) {
            let (p, c) = tree.ends(li);
            hgl0[c] = hgl0[p] - headloss[li];
        }
    }

    // Pump head: the pump raises every node strictly below it, so the requirement is the largest
    // deficit (minimum pressure minus HGL) among them.
    let pump_head = match pump {
        Some(p) => (0..n)
            .filter(|&k| k != p && tree.is_at_or_below(k, p))
            .map(|k| nodes[k].ground_m + std.min_pressure_m - hgl0[k])
            .fold(0.0, f64::max),
        None => 0.0,
    };

    let hgl: Vec<f64> = (0..n)
        .map(|k| match pump {
            Some(p) if k != p && tree.is_at_or_below(k, p) => hgl0[k] + pump_head,
            _ => hgl0[k],
        })
        .collect();

    let mut warnings = Vec::new();
    let mut node_results = Vec::with_capacity(n);
    for &k in tree.order() {
        let pressure = hgl[k] - nodes[k].ground_m;
        // The source is not a service node: its "pressure" is TWL minus ground, not checked.
        let service = k != root;
        if service && pressure < std.min_pressure_m - 1e-9 {
            warnings.push(format!(
                "{}: pressure {pressure:.1} m is below {} m",
                nodes[k].id, std.min_pressure_m
            ));
        }
        if service && pressure > std.max_pressure_m {
            warnings.push(format!(
                "{}: pressure {pressure:.1} m is above {} m; pressure management is needed",
                nodes[k].id, std.max_pressure_m
            ));
        }
        node_results.push(NodeResult {
            id: nodes[k].id.clone(),
            ground_m: nodes[k].ground_m,
            avg_lps: avg[k] * 1000.0,
            peak_lps: peak[k] * 1000.0,
            hgl_m: hgl[k],
            pressure_m: pressure,
        });
    }

    let pump_design = pump.map(|p| {
        let flow = sub_peak[p];
        let power = RHO_G_KW_PER_M3S_M * flow * pump_head / std.pump_efficiency;
        if pump_head <= 0.0 {
            warnings.push(format!(
                "{}: pump station not needed; no node below it is short of minimum pressure",
                nodes[p].id
            ));
        }
        PumpDesign {
            node: nodes[p].id.clone(),
            head_m: pump_head,
            flow_m3s: flow,
            power_kw: power,
        }
    });

    Ok(Design {
        pipes: pipe_by_link.into_iter().flatten().collect(),
        nodes: node_results,
        source: nodes[root].id.clone(),
        reservoir_twl_m: inputs.reservoir_twl_m,
        total_avg_lps: sub_avg[root] * 1000.0,
        total_peak_lps: sub_peak[root] * 1000.0,
        reservoir_volume_m3: sub_avg[root] * SECONDS_PER_DAY * std.storage_days,
        pump: pump_design,
        warnings,
    })
}

/// Indicative BOQ. Main quantity is the total pipe length in metres.
pub fn boq(d: &Design, std: &Std) -> Result<Boq, WaterError> {
    let mut inputs: Vec<BoqInput> = Vec::new();
    for (k, &mm) in CATALOGUE_MM.iter().enumerate() {
        let len: f64 = d
            .pipes
            .iter()
            .filter(|p| p.dn_mm == mm)
            .map(|p| p.length_m)
            .sum();
        if len > 0.0 {
            inputs.push(BoqInput {
                item: format!("Water main DN{mm}"),
                quantity: len,
                unit: "m",
                rate_key: RATE_KEYS[k],
            });
        }
    }
    inputs.push(BoqInput {
        item: "Trench excavation".into(),
        quantity: d.pipes.iter().map(|p| p.trench_m3).sum(),
        unit: "m3",
        rate_key: "rate_excavation_nzd_per_m3",
    });
    inputs.push(BoqInput {
        item: "Reservoir storage".into(),
        quantity: d.reservoir_volume_m3,
        unit: "m3",
        rate_key: "rate_reservoir_nzd_per_m3",
    });
    if let Some(p) = d.pump.as_ref().filter(|p| p.head_m > 0.0) {
        inputs.push(BoqInput {
            item: "Pump station".into(),
            quantity: 1.0,
            unit: "each",
            rate_key: "rate_pump_station_nzd_each",
        });
        inputs.push(BoqInput {
            item: "Pump duty".into(),
            quantity: p.power_kw,
            unit: "kW",
            rate_key: "rate_pump_nzd_per_kw",
        });
    }
    let total_pipe_m: f64 = d.pipes.iter().map(|p| p.length_m).sum();
    Ok(build_boq(&inputs, std, total_pipe_m, "m")?)
}

#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    pub standards_name: String,
    pub design: Design,
    pub boq: Boq,
    pub warnings: Vec<String>,
}

pub fn build(inputs: &WaterInputs, set: &StandardsSet, today: Date) -> Result<Report, WaterError> {
    let std = Std::from_set(set)?;
    let design = design(inputs, &std)?;
    let boq = boq(&design, &std)?;
    let mut warnings = stale_warnings(set, "rate_", today);
    warnings.extend(design.warnings.iter().cloned());
    Ok(Report {
        name: inputs.name.clone(),
        standards_name: set.meta_text("name").unwrap_or("").to_string(),
        design,
        boq,
        warnings,
    })
}

pub fn to_json(r: &Report) -> Value {
    let d = &r.design;
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "network": r.name,
        "standards": r.standards_name,
        "source": { "node": d.source, "twl_m": d.reservoir_twl_m },
        "demand": {
            "total_avg_lps": d.total_avg_lps,
            "total_peak_lps": d.total_peak_lps,
        },
        "reservoir": { "storage_m3": d.reservoir_volume_m3 },
        "pump": d.pump.as_ref().map(|p| json!({
            "node": p.node, "head_m": p.head_m, "flow_m3s": p.flow_m3s, "power_kw": p.power_kw,
        })),
        "pipes": d.pipes.iter().map(|p| json!({
            "id": p.id, "from": p.from, "to": p.to, "length_m": p.length_m,
            "peak_flow_m3s": p.peak_flow_m3s, "dn_mm": p.dn_mm,
            "velocity_ms": p.velocity_ms, "headloss_m": p.headloss_m,
            "gradient_m_per_km": p.gradient_m_per_km, "trench_m3": p.trench_m3,
        })).collect::<Vec<_>>(),
        "nodes": d.nodes.iter().map(|n| json!({
            "id": n.id, "ground_m": n.ground_m, "avg_lps": n.avg_lps,
            "peak_lps": n.peak_lps, "hgl_m": n.hgl_m, "pressure_m": n.pressure_m,
        })).collect::<Vec<_>>(),
        "boq": {
            "lines": r.boq.lines.iter().map(|l| json!({
                "item": l.item, "quantity": l.quantity, "unit": l.unit,
                "rate": l.rate, "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": r.boq.currency_label, "total": r.boq.total,
            "cost_per_km": r.boq.cost_per_main_unit * 1000.0,
        },
        "warnings": r.warnings,
    })
}

pub fn to_text(r: &Report) -> String {
    let d = &r.design;
    let mut s = format!(
        "WATER SUPPLY: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n",
        r.name
    );
    s.push_str(&format!(
        "Source {} at TWL {:.2} m; average demand {:.1} L/s, peak {:.1} L/s; reservoir {:.0} m3\n\n",
        d.source, d.reservoir_twl_m, d.total_avg_lps, d.total_peak_lps, d.reservoir_volume_m3
    ));
    s.push_str("Pipes\n");
    s.push_str("  link     peak L/s  DN(mm)  V(m/s)  headloss m  grad m/km  length m\n");
    for p in &d.pipes {
        s.push_str(&format!(
            "  {:<8} {:>8.2}  {:>6}  {:>6.2}  {:>10.2}  {:>9.2}  {:>8.1}\n",
            p.id,
            p.peak_flow_m3s * 1000.0,
            p.dn_mm,
            p.velocity_ms,
            p.headloss_m,
            p.gradient_m_per_km,
            p.length_m
        ));
    }
    s.push_str("\nNodes\n");
    s.push_str("  node   ground m  avg L/s  peak L/s  HGL m    pressure m\n");
    for n in &d.nodes {
        s.push_str(&format!(
            "  {:<6} {:>8.2}  {:>7.1}  {:>8.1}  {:>7.2}  {:>10.1}\n",
            n.id, n.ground_m, n.avg_lps, n.peak_lps, n.hgl_m, n.pressure_m
        ));
    }
    if let Some(p) = &d.pump {
        s.push_str(&format!(
            "\nPump station at {}: head {:.2} m, flow {:.2} L/s, power {:.2} kW\n",
            p.node,
            p.head_m,
            p.flow_m3s * 1000.0,
            p.power_kw
        ));
    }
    s.push_str(&format!("\nIndicative BOQ ({})\n", r.boq.currency_label));
    s.push_str(&format!("{}\n\n", r.boq));
    s.push_str("Not checked\n");
    for item in NOT_CHECKED {
        s.push_str(&format!("  - {item}\n"));
    }
    if !r.warnings.is_empty() {
        s.push_str("\nWarnings\n");
        for w in &r.warnings {
            s.push_str(&format!("  ! {w}\n"));
        }
    }
    s
}

pub fn boq_csv(r: &Report) -> Result<String, civil_output::OutputError> {
    let mut rows: Vec<Vec<String>> = r
        .boq
        .lines
        .iter()
        .map(|l| {
            vec![
                l.item.clone(),
                format!("{:.2}", l.quantity),
                l.unit.to_string(),
                format!("{:.2}", l.rate),
                format!("{:.2}", l.cost),
            ]
        })
        .collect();
    rows.push(vec![
        format!("Total ({})", r.boq.currency_label),
        String::new(),
        String::new(),
        String::new(),
        format!("{:.2}", r.boq.total),
    ]);
    civil_output::csv_table::csv_table(&["item", "quantity", "unit", "rate", "cost"], &rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> StandardsSet {
        reference_standards().unwrap()
    }

    fn today() -> Date {
        Date::parse("2026-12-23").unwrap()
    }

    fn std() -> Std {
        Std::from_set(&set()).unwrap()
    }

    /// One reservoir, one 100 m main, one demand node of 10 L/s average (20 L/s peak).
    fn one_main(ground: f64, pump: Option<&str>) -> WaterInputs {
        WaterInputs {
            name: "one main".into(),
            reservoir_twl_m: 90.0,
            nodes: vec![
                Node {
                    id: "R".into(),
                    ground_m: 70.0,
                    invert_m: 68.8,
                },
                Node {
                    id: "A".into(),
                    ground_m: ground,
                    invert_m: ground - 1.2,
                },
            ],
            links: vec![Link {
                id: "R-A".into(),
                from: "R".into(),
                to: "A".into(),
                length_m: 100.0,
            }],
            demands: vec![Demand {
                node: "A".into(),
                avg_lps: 10.0,
            }],
            pump_at: pump.map(String::from),
        }
    }

    #[test]
    fn single_main_is_sized_by_gradient_and_hgl_falls_by_hazen_williams() {
        // Peak 0.02 m³/s, C = 120. DN150 has gradient ≈ 0.0110 m/m (over 0.010), so DN200 is
        // chosen: gradient ≈ 0.0027 m/m, velocity 0.64 m/s.
        let d = design(&one_main(60.0, None), &std()).unwrap();
        let p = &d.pipes[0];
        assert_eq!(p.dn_mm, 200);
        let h = hazen_williams_headloss_m(0.02, 100.0, 0.2, 120.0).unwrap();
        assert!((p.headloss_m - h).abs() < 1e-12);
        let a = d.nodes.iter().find(|n| n.id == "A").unwrap();
        assert!((a.hgl_m - (90.0 - h)).abs() < 1e-9);
        assert!((a.pressure_m - (90.0 - h - 60.0)).abs() < 1e-9);
        assert!(d.pump.is_none());
    }

    #[test]
    fn pump_head_is_the_largest_deficit_below_it() {
        // Ground 95 with TWL 90 is under pressure: deficit = 95 + 20 - HGL (about 90 - h).
        // Pump at R is not allowed, so put it at a node with a main below it.
        let mut inputs = one_main(95.0, Some("R"));
        assert!(matches!(
            design(&inputs, &std()),
            Err(WaterError::PumpAtSource)
        ));
        // Add a pump node between R and A: R -> P -> A.
        inputs.nodes.insert(
            1,
            Node {
                id: "P".into(),
                ground_m: 70.0,
                invert_m: 68.8,
            },
        );
        inputs.links = vec![
            Link {
                id: "R-P".into(),
                from: "R".into(),
                to: "P".into(),
                length_m: 100.0,
            },
            Link {
                id: "P-A".into(),
                from: "P".into(),
                to: "A".into(),
                length_m: 100.0,
            },
        ];
        inputs.pump_at = Some("P".into());
        let d = design(&inputs, &std()).unwrap();
        let h_rp = d.pipes.iter().find(|p| p.id == "R-P").unwrap().headloss_m;
        let h_pa = d.pipes.iter().find(|p| p.id == "P-A").unwrap().headloss_m;
        let hgl_a_no_pump = 90.0 - h_rp - h_pa;
        let need = 95.0 + 20.0 - hgl_a_no_pump;
        let pump = d.pump.unwrap();
        assert!(
            (pump.head_m - need).abs() < 1e-9,
            "head {} vs {need}",
            pump.head_m
        );
        // Power = 9.81 · Q · H / η with Q = 0.02 m³/s, η = 0.7.
        let expected_kw = 9.81 * 0.02 * need / 0.7;
        assert!((pump.power_kw - expected_kw).abs() < 1e-9);
        let a = d.nodes.iter().find(|n| n.id == "A").unwrap();
        assert!(
            (a.pressure_m - 20.0).abs() < 1e-9,
            "the largest deficit sets exactly minimum pressure"
        );
    }

    #[test]
    fn reference_network_needs_the_pump_for_the_hill_node() {
        let d = design(&WaterInputs::reference(), &std()).unwrap();
        let pump = d.pump.as_ref().unwrap();
        assert_eq!(pump.node, "J1");
        assert!(pump.head_m > 0.0, "H1 at 85 m needs a pump");
        for n in &d.nodes {
            assert!(
                n.pressure_m >= 20.0 - 1e-9,
                "{} below minimum after pumping",
                n.id
            );
        }
        assert!(
            d.warnings.iter().all(|w| !w.contains("below")),
            "{:?}",
            d.warnings
        );
    }

    #[test]
    fn without_pump_the_hill_node_is_reported_below_minimum() {
        let mut inputs = WaterInputs::reference();
        inputs.pump_at = None;
        let d = design(&inputs, &std()).unwrap();
        assert!(d.pump.is_none());
        assert!(d
            .warnings
            .iter()
            .any(|w| w.starts_with("H1:") && w.contains("below")));
    }

    #[test]
    fn subtree_demand_adds_downstream_and_storage_is_a_day_of_average_demand() {
        let d = design(&WaterInputs::reference(), &std()).unwrap();
        assert!((d.total_avg_lps - 14.0).abs() < 1e-9);
        assert!((d.total_peak_lps - 28.0).abs() < 1e-9);
        // 14 L/s for one day = 14/1000 · 86400 = 1209.6 m³, storage days = 1.0.
        assert!((d.reservoir_volume_m3 - 1209.6).abs() < 1e-6);
        // The pump lifts everything below J1: peak flow 28 L/s.
        assert!((d.pump.unwrap().flow_m3s - 0.028).abs() < 1e-12);
    }

    #[test]
    fn boq_total_equals_sum_and_reports_per_km() {
        let r = build(&WaterInputs::reference(), &set(), today()).unwrap();
        let sum: f64 = r.boq.lines.iter().map(|l| l.cost).sum();
        assert!((r.boq.total - civil_boq::round2(sum)).abs() < 1e-9);
        let total_m: f64 = r.design.pipes.iter().map(|p| p.length_m).sum();
        assert!((total_m - 1850.0).abs() < 1e-9, "300+400+350+200+600");
        assert!((r.boq.cost_per_main_unit - civil_boq::round2(r.boq.total / 1850.0)).abs() < 1e-9);
    }

    #[test]
    fn rejects_bad_inputs_with_typed_errors() {
        let mut bad = WaterInputs::reference();
        bad.demands[0].avg_lps = -1.0;
        assert!(matches!(
            build(&bad, &set(), today()),
            Err(WaterError::Validation(_))
        ));
        let mut unknown = WaterInputs::reference();
        unknown.demands[0].node = "Z".into();
        assert!(matches!(
            build(&unknown, &set(), today()),
            Err(WaterError::UnknownNode(_))
        ));
        let mut huge = WaterInputs::reference();
        huge.demands[0].avg_lps = 5000.0;
        assert!(matches!(
            build(&huge, &set(), today()),
            Err(WaterError::NoCatalogueSize { .. })
        ));
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&WaterInputs::reference(), &set(), today()).unwrap();
        let b = build(&WaterInputs::reference(), &set(), today()).unwrap();
        assert_eq!(a.design, b.design);
        assert_eq!(a.boq, b.boq);
    }
}
