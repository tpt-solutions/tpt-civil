//! Concept-level stormwater (spec Phase 4): rational runoff, gravity pipe network sized by full-bore
//! Manning flow, a detention pond at the outfall, and an indicative BOQ.
//!
//! Simplifications (listed in every report): one design inlet time for all links (no time of
//! concentration iteration); full-bore capacity; placeholder IDF curve; level-free cover check
//! only at upstream ends. Concept level only.

pub mod input_file;
use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;
use tpt_civil_network::hydraulics::{full_velocity_ms, smallest_diameter_for};
use tpt_civil_network::{Link, Network, NetworkError, Node};
use tpt_civil_standards::{review_warnings, Date, Formula, StandardsError, StandardsSet};

pub const REFERENCE_NZ_TOML: &str = include_str!("../data/reference-nz.toml");

/// The default standards: generic placeholders (region GEN, currency CUR), no country's code.
/// Use `REFERENCE_NZ_TOML` for the NZ example, or an engineer's profile with --standards.
pub const DEFAULT_TOML: &str = include_str!("../data/generic-si.toml");

/// Reference profile: built-in NZ placeholder values with provenance. Not a design basis.
pub fn reference_standards() -> Result<StandardsSet, StandardsError> {
    StandardsSet::from_toml_str(DEFAULT_TOML)
}

/// Standards for this app: the region profile at `path` when given, else the reference profile.
pub fn standards_from(path: Option<&std::path::Path>) -> Result<StandardsSet, StandardsError> {
    match path {
        Some(p) => tpt_civil_standards::read_standards_file(p),
        None => reference_standards(),
    }
}

/// Standard concrete pipe sizes, mm, ascending. Each has a rate key in the standards file.
pub const CATALOGUE_MM: [u32; 9] = [300, 375, 450, 525, 600, 750, 900, 1050, 1200];
const RATE_KEYS: [&str; 9] = [
    "rate_pipe_per_m_300",
    "rate_pipe_per_m_375",
    "rate_pipe_per_m_450",
    "rate_pipe_per_m_525",
    "rate_pipe_per_m_600",
    "rate_pipe_per_m_750",
    "rate_pipe_per_m_900",
    "rate_pipe_per_m_1050",
    "rate_pipe_per_m_1200",
];

pub const NOT_CHECKED: [&str; 9] = [
    "Design rainfall: the IDF curve is a placeholder until site data is entered",
    "Climate change allowance and antecedent conditions",
    "Time of concentration per catchment and inlet capacity (one inlet time is used)",
    "Overland flow paths, ponding and flood routing for storms above the design event",
    "Partial-depth flow, hydraulic jumps, junction and bend losses",
    "Pipe bedding, cover loads and buried strength",
    "Receiving water quality, erosion and outfall structure",
    "Detention pond geometry, outlet control, spillway, freeboard and embankment safety",
    "Consents and land requirements",
];

pub const CAVEAT: &str =
    "Concept-level stormwater estimate for option comparison and cost planning. \
Not a design. The rainfall curve is a placeholder, pipe capacity is full-bore, and rates are \
indicative. A qualified engineer must check hydrology, hydraulics and every quantity before use.";

/// Conversion: rainfall intensity in mm/h over an area in km² gives m³/s as i·A / 3.6.
const MM_KM2_PER_H_TO_M3S: f64 = 1.0 / 3.6;

#[derive(Debug, Error)]
pub enum DrainageError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Network(#[from] NetworkError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error("link '{link}' carries {flow_m3s:.3} m3/s, more than the largest {max_mm} mm pipe on its slope")]
    NoCatalogueSize {
        link: String,
        flow_m3s: f64,
        max_mm: u32,
    },
    #[error("catchment node '{0}' is not in the network")]
    UnknownCatchmentNode(String),
    #[error("total catchment area must be positive")]
    NoCatchment,
    #[error("internal check failed: {0}")]
    Internal(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Idf {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

impl Idf {
    /// Intensity in mm/h for a duration in minutes.
    pub fn intensity_mm_h(&self, duration_min: f64) -> f64 {
        self.a / (duration_min + self.b).powf(self.c)
    }
}

/// Rational method peak flow, m³/s. `area_ha` is in hectares.
pub fn rational_m3s(c: f64, intensity_mm_h: f64, area_ha: f64) -> f64 {
    c * intensity_mm_h * (area_ha / 100.0) * MM_KM2_PER_H_TO_M3S
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Detention {
    pub volume_m3: f64,
    pub critical_duration_min: f64,
    pub peak_inflow_m3s: f64,
    pub allowable_outflow_m3s: f64,
}

/// Storage by the rational storage method: for each duration t, storage = (Q_in(t) - Q_allow) t.
/// The allowable outflow is the pre-development peak at the reference duration (the catchment
/// time of concentration). Only storms at least that long are tested, because shorter storms
/// are more intense and would require storage for the wrong reason. Storage is the maximum over
/// whole-minute durations from the reference duration to `max_duration_min`; zero when no
/// storage is needed.
pub fn detention_volume(
    area_ha: f64,
    c_post: f64,
    c_pre: f64,
    idf: Idf,
    reference_duration_min: f64,
    max_duration_min: u32,
) -> Detention {
    let q_allow = rational_m3s(c_pre, idf.intensity_mm_h(reference_duration_min), area_ha);
    let mut best = Detention {
        volume_m3: 0.0,
        critical_duration_min: 0.0,
        peak_inflow_m3s: rational_m3s(c_post, idf.intensity_mm_h(reference_duration_min), area_ha),
        allowable_outflow_m3s: q_allow,
    };
    let first = (reference_duration_min.ceil() as u32).max(1);
    for t in first..=max_duration_min {
        let q_in = rational_m3s(c_post, idf.intensity_mm_h(t as f64), area_ha);
        let v = (q_in - q_allow) * t as f64 * 60.0;
        if v > best.volume_m3 {
            best.volume_m3 = v;
            best.critical_duration_min = t as f64;
        }
    }
    best
}

/// Typed standards for the stormwater model.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub idf: Idf,
    pub design_duration_min: f64,
    pub pre_development_c: f64,
    pub manning_n: f64,
    pub min_cover_m: f64,
    pub min_velocity_ms: f64,
    pub max_velocity_ms: f64,
    pub trench_width_allowance_m: f64,
    pub detention_max_min: u32,
    pub rates: std::collections::BTreeMap<String, f64>,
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
            idf: Idf {
                a: set.value("idf_a")?,
                b: set.value("idf_b")?,
                c: set.value("idf_c")?,
            },
            design_duration_min: set.value("design_duration_min")?,
            pre_development_c: set.value("pre_development_c")?,
            manning_n: set.value("manning_n_concrete")?,
            min_cover_m: set.value("min_cover_m")?,
            min_velocity_ms: set.value("min_velocity_ms")?,
            max_velocity_ms: set.value("max_velocity_ms")?,
            trench_width_allowance_m: set.value("trench_width_allowance_m")?,
            detention_max_min: set.value("detention_duration_max_min")? as u32,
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
pub struct Catchment {
    pub node: String,
    pub area_ha: f64,
    pub c: f64,
}

/// Everything that defines the stormwater system.
#[derive(Debug, Clone, PartialEq)]
pub struct DrainageInputs {
    pub name: String,
    pub nodes: Vec<Node>,
    pub links: Vec<Link>,
    pub catchments: Vec<Catchment>,
    /// Detention storage at the outfall.
    pub detention: bool,
}

impl DrainageInputs {
    /// Reference network: a 5-node tree with four catchments and an outfall. Synthetic.
    pub fn reference() -> Self {
        let node = |id: &str, ground: f64, invert: f64| Node {
            id: id.into(),
            ground_m: ground,
            invert_m: invert,
        };
        let link = |id: &str, from: &str, to: &str, len: f64| Link {
            id: id.into(),
            from: from.into(),
            to: to.into(),
            length_m: len,
        };
        DrainageInputs {
            name: "Reference stormwater network (synthetic)".into(),
            nodes: vec![
                node("A", 52.0, 49.0),
                node("B", 51.5, 48.0),
                node("C", 50.5, 46.8),
                node("D", 50.0, 45.4),
                node("O", 45.0, 44.5),
            ],
            links: vec![
                link("A-C", "A", "C", 150.0),
                link("B-C", "B", "C", 120.0),
                link("C-D", "C", "D", 200.0),
                link("D-O", "D", "O", 80.0),
            ],
            catchments: vec![
                Catchment {
                    node: "A".into(),
                    area_ha: 4.0,
                    c: 0.7,
                },
                Catchment {
                    node: "B".into(),
                    area_ha: 3.0,
                    c: 0.6,
                },
                Catchment {
                    node: "C".into(),
                    area_ha: 2.0,
                    c: 0.8,
                },
                Catchment {
                    node: "D".into(),
                    area_ha: 1.0,
                    c: 0.5,
                },
            ],
            detention: true,
        }
    }

    pub fn validate(&self) -> Result<(), DrainageError> {
        for c in &self.catchments {
            check_range("area_ha", c.area_ha, 0.0, 100_000.0)?;
            check_range("c", c.c, 0.0, 1.0)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LinkDesign {
    pub id: String,
    pub from: String,
    pub to: String,
    pub length_m: f64,
    pub slope: f64,
    pub flow_m3s: f64,
    pub dn_mm: u32,
    pub diameter_m: f64,
    pub velocity_ms: f64,
    pub capacity_m3s: f64,
    pub trench_m3: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub links: Vec<LinkDesign>,
    pub manholes: usize,
    pub design_duration_min: f64,
    pub total_area_ha: f64,
    pub c_weighted: f64,
    pub outfall_peak_m3s: f64,
    pub detention: Option<Detention>,
    pub warnings: Vec<String>,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// Size the network in dependency order (upstream first). Each link takes the smallest standard
/// pipe that carries its flow on its slope, and never less than any pipe entering its upstream
/// node (diameters do not decrease downstream).
pub fn design(inputs: &DrainageInputs, std: &Std) -> Result<Design, DrainageError> {
    inputs.validate()?;
    let net = Network::new(inputs.nodes.clone(), inputs.links.clone())?;
    let index = |id: &str| -> Result<usize, DrainageError> {
        net.nodes()
            .iter()
            .position(|n| n.id == id)
            .ok_or_else(|| DrainageError::UnknownCatchmentNode(id.to_string()))
    };

    let mut local_flow = vec![0.0; net.nodes().len()];
    let mut total_area = 0.0;
    let mut c_area = 0.0;
    let mut formulas = Vec::new();
    let design_i = std.idf.intensity_mm_h(std.design_duration_min);
    formulas.push(Formula::new(
        "design rainfall intensity (mm/h)",
        format!(
            "a {:.2} / (t {:.1} + b {:.2})^c {:.3} = {design_i:.3}",
            std.idf.a, std.design_duration_min, std.idf.b, std.idf.c
        ),
    ));
    for c in &inputs.catchments {
        let i = index(&c.node)?;
        let q = rational_m3s(c.c, design_i, c.area_ha);
        formulas.push(Formula::new(
            &format!("catchment {} flow (m3/s)", c.node),
            format!(
                "rational method: C {:.2} x I {design_i:.3} x area {:.3} ha / 100 x 1/3.6 = {q:.4}",
                c.c, c.area_ha
            ),
        ));
        local_flow[i] += q;
        total_area += c.area_ha;
        c_area += c.c * c.area_ha;
    }
    if total_area <= 0.0 {
        return Err(DrainageError::NoCatchment);
    }
    let cumulative = net.accumulate_upstream(&local_flow);
    let catalogue_m: Vec<f64> = CATALOGUE_MM.iter().map(|&mm| mm as f64 / 1000.0).collect();

    let mut diam_of_link = vec![0.0_f64; net.links().len()];
    let mut links_out = Vec::with_capacity(net.links().len());
    let mut warnings = Vec::new();
    for &i in net.order() {
        let Some(li) = net.outgoing(i) else { continue };
        let link = &net.links()[li];
        let (from, to) = net.ends(li);
        let flow = cumulative[i];
        let slope = net.slope(li);
        let upstream_max = net
            .incoming(i)
            .iter()
            .map(|&k| diam_of_link[k])
            .fold(0.0, f64::max);
        let d = smallest_diameter_for(flow, slope, std.manning_n, &catalogue_m)?
            .ok_or_else(|| DrainageError::NoCatalogueSize {
                link: link.id.clone(),
                flow_m3s: flow,
                max_mm: 1200,
            })?
            .max(upstream_max);
        let dn_mm = (d * 1000.0).round() as u32;
        diam_of_link[li] = d;
        let velocity = full_velocity_ms(d, slope, std.manning_n)?;
        let capacity = tpt_civil_network::hydraulics::full_capacity_m3s(d, slope, std.manning_n)?;
        if velocity < std.min_velocity_ms {
            warnings.push(format!(
                "{}: full-bore velocity {velocity:.2} m/s is below {} m/s",
                link.id, std.min_velocity_ms
            ));
        }
        if velocity > std.max_velocity_ms {
            warnings.push(format!(
                "{}: full-bore velocity {velocity:.2} m/s is above {} m/s",
                link.id, std.max_velocity_ms
            ));
        }
        let up = &net.nodes()[from];
        let cover = up.ground_m - (up.invert_m + d);
        if cover < std.min_cover_m {
            warnings.push(format!(
                "{}: cover at {} is {cover:.2} m, below {} m",
                link.id, up.id, std.min_cover_m
            ));
        }
        let down = &net.nodes()[to];
        let mean_depth = ((up.ground_m - up.invert_m) + (down.ground_m - down.invert_m)) / 2.0;
        let trench = link.length_m * (d + std.trench_width_allowance_m) * mean_depth;
        formulas.push(Formula::new(
            &format!("link {} pipe", link.id),
            format!(
                "flow {flow:.4} m3/s on slope {slope:.4}: smallest standard pipe is DN{dn} (D {d:.3} m, capacity {capacity:.4} m3/s); full velocity {velocity:.2} m/s; trench {trench:.2} m3 = length {:.2} x (D {d:.3} + allowance {:.2}) x mean depth {mean_depth:.3}",
                link.length_m, std.trench_width_allowance_m,
                dn = (d * 1000.0).round() as u32
            ),
        ));
        links_out.push(LinkDesign {
            id: link.id.clone(),
            from: up.id.clone(),
            to: down.id.clone(),
            length_m: link.length_m,
            slope,
            flow_m3s: flow,
            dn_mm,
            diameter_m: d,
            velocity_ms: velocity,
            capacity_m3s: capacity,
            trench_m3: trench,
        });
    }

    let outfall = (0..net.nodes().len())
        .find(|&i| net.outgoing(i).is_none())
        .ok_or(DrainageError::Internal("a checked network has no outfall"))?;
    let detention = if inputs.detention {
        Some(detention_volume(
            total_area,
            c_area / total_area,
            std.pre_development_c,
            std.idf,
            std.design_duration_min,
            std.detention_max_min,
        ))
    } else {
        None
    };
    formulas.push(Formula::new(
        "outfall peak flow (m3/s)",
        format!(
            "sum of upstream local flows at the outfall = {:.4}",
            cumulative[outfall]
        ),
    ));
    if let Some(det) = detention {
        formulas.push(Formula::new(
            "detention volume (m3)",
            format!(
                "rational storage: max over t of (Q_in(t) - Q_allow {:.4}) x t x 60; Q_allow = C_pre {:.2} x I({:.1}) x area {:.3} ha / 100 x 1/3.6; critical t {:.0} min = {:.2}",
                det.allowable_outflow_m3s,
                std.pre_development_c,
                std.design_duration_min,
                total_area,
                det.critical_duration_min,
                det.volume_m3
            ),
        ));
    }
    Ok(Design {
        links: links_out,
        formulas,
        manholes: net.nodes().len(),
        design_duration_min: std.design_duration_min,
        total_area_ha: total_area,
        c_weighted: c_area / total_area,
        outfall_peak_m3s: cumulative[outfall],
        detention,
        warnings,
    })
}

/// Indicative BOQ. Main quantity is the total catchment area in hectares.
pub fn boq(d: &Design, std: &Std) -> Result<Boq, DrainageError> {
    let mut inputs: Vec<BoqInput> = Vec::new();
    for (k, &mm) in CATALOGUE_MM.iter().enumerate() {
        let len: f64 = d
            .links
            .iter()
            .filter(|l| l.dn_mm == mm)
            .map(|l| l.length_m)
            .sum();
        if len > 0.0 {
            inputs.push(BoqInput {
                item: format!("Concrete pipe DN{mm}"),
                quantity: len,
                unit: "m",
                rate_key: RATE_KEYS[k],
            });
        }
    }
    inputs.push(BoqInput {
        item: "Trench excavation".into(),
        quantity: d.links.iter().map(|l| l.trench_m3).sum(),
        unit: "m3",
        rate_key: "rate_excavation_per_m3",
    });
    inputs.push(BoqInput {
        item: "Manholes".into(),
        quantity: d.manholes as f64,
        unit: "each",
        rate_key: "rate_manhole_each",
    });
    inputs.push(BoqInput {
        item: "Detention pond excavation".into(),
        quantity: d.detention.map(|x| x.volume_m3).unwrap_or(0.0),
        unit: "m3",
        rate_key: "rate_pond_excavation_per_m3",
    });
    Ok(build_boq(&inputs, std, d.total_area_ha, "ha")?)
}

#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    pub standards_name: String,
    pub design: Design,
    pub boq: Boq,
    pub warnings: Vec<String>,
}

pub fn build(
    inputs: &DrainageInputs,
    set: &StandardsSet,
    today: Date,
) -> Result<Report, DrainageError> {
    let std = Std::from_set(set)?;
    let design = design(inputs, &std)?;
    let boq = boq(&design, &std)?;
    let mut warnings = review_warnings(set, today);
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
        "catchment": {
            "total_area_ha": d.total_area_ha,
            "weighted_c": d.c_weighted,
            "design_duration_min": d.design_duration_min,
        },
        "outfall_peak_m3s": d.outfall_peak_m3s,
        "pipes": d.links.iter().map(|l| json!({
            "id": l.id, "from": l.from, "to": l.to, "length_m": l.length_m,
            "slope": l.slope, "flow_m3s": l.flow_m3s, "dn_mm": l.dn_mm,
            "velocity_ms": l.velocity_ms, "capacity_m3s": l.capacity_m3s,
            "trench_m3": l.trench_m3,
        })).collect::<Vec<_>>(),
        "manholes": d.manholes,
        "detention": d.detention.map(|x| json!({
            "volume_m3": x.volume_m3,
            "critical_duration_min": x.critical_duration_min,
            "peak_inflow_m3s": x.peak_inflow_m3s,
            "allowable_outflow_m3s": x.allowable_outflow_m3s,
        })),
        "boq": {
            "lines": r.boq.lines.iter().map(|l| json!({
                "item": l.item, "quantity": l.quantity, "unit": l.unit,
                "rate": l.rate, "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": r.boq.currency_label, "total": r.boq.total,
            "cost_per_ha": r.boq.cost_per_main_unit,
        },
        "warnings": r.warnings,
    })
}

pub fn to_text(r: &Report) -> String {
    let d = &r.design;
    let mut s = format!(
        "STORMWATER: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n",
        r.name
    );
    s.push_str(&format!(
        "Catchment {:.1} ha, weighted C {:.2}; outfall peak {:.3} m3/s (design inlet {:.0} min)\n\n",
        d.total_area_ha, d.c_weighted, d.outfall_peak_m3s, d.design_duration_min
    ));
    s.push_str("Pipes\n");
    s.push_str("  link     flow m3/s  DN(mm)  slope    V(m/s)  cap m3/s  length m\n");
    for l in &d.links {
        s.push_str(&format!(
            "  {:<8} {:>9.3}  {:>6}  {:>6.4}  {:>6.2}  {:>8.3}  {:>8.1}\n",
            l.id, l.flow_m3s, l.dn_mm, l.slope, l.velocity_ms, l.capacity_m3s, l.length_m
        ));
    }
    if let Some(det) = d.detention {
        s.push_str(&format!(
            "\nDetention at outfall: {:.0} m3 storage, critical duration {:.0} min, \
             peak inflow {:.3} m3/s, allowable outflow {:.3} m3/s\n",
            det.volume_m3,
            det.critical_duration_min,
            det.peak_inflow_m3s,
            det.allowable_outflow_m3s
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

pub fn boq_csv(r: &Report) -> Result<String, tpt_civil_output::OutputError> {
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
    tpt_civil_output::csv_table::csv_table(&["item", "quantity", "unit", "rate", "cost"], &rows)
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

    #[test]
    fn idf_intensity_hand_calculated() {
        // i(10) = 900 / (10 + 8)^0.75 = 900 / 18^0.75.
        let idf = Idf {
            a: 900.0,
            b: 8.0,
            c: 0.75,
        };
        assert!((idf.intensity_mm_h(10.0) - 900.0 / 18.0_f64.powf(0.75)).abs() < 1e-9);
    }

    #[test]
    fn rational_method_hand_calculated() {
        // C 0.5, i 100 mm/h, A 10 ha = 0.1 km²: Q = 0.5 * 100 * 0.1 / 3.6 = 1.3889 m³/s.
        let q = rational_m3s(0.5, 100.0, 10.0);
        assert!((q - 0.5 * 100.0 * 0.1 / 3.6).abs() < 1e-12);
        assert!((q - 1.38889).abs() < 1e-4);
    }

    #[test]
    fn detention_storage_is_positive_when_inflow_exceeds_allowable() {
        let idf = Idf {
            a: 900.0,
            b: 8.0,
            c: 0.75,
        };
        let det = detention_volume(10.0, 0.67, 0.3, idf, 10.0, 180);
        assert!(det.volume_m3 > 0.0);
        assert!(det.peak_inflow_m3s > det.allowable_outflow_m3s);
        assert!(det.critical_duration_min >= 1.0 && det.critical_duration_min <= 180.0);
        // Same runoff coefficient before and after: no storage is needed for storms at or after
        // the reference duration.
        let none = detention_volume(10.0, 0.3, 0.3, idf, 10.0, 180);
        assert_eq!(none.volume_m3, 0.0);
    }

    #[test]
    fn storage_matches_the_rational_storage_formula_at_its_critical_duration() {
        let idf = Idf {
            a: 900.0,
            b: 8.0,
            c: 0.75,
        };
        let det = detention_volume(10.0, 0.67, 0.3, idf, 10.0, 180);
        let t = det.critical_duration_min;
        let q_in = rational_m3s(0.67, idf.intensity_mm_h(t), 10.0);
        let v = (q_in - det.allowable_outflow_m3s) * t * 60.0;
        assert!((v - det.volume_m3).abs() < 1e-6);
    }

    #[test]
    fn reference_network_sizes_pipes_upstream_first_and_never_shrinks_downstream() {
        let std = Std::from_set(&set()).unwrap();
        let d = design(&DrainageInputs::reference(), &std).unwrap();
        assert_eq!(d.links.len(), 4);
        let dia = |id: &str| d.links.iter().find(|l| l.id == id).unwrap().dn_mm;
        // The downstream link C-D carries the sum of A-C and B-C and the C area, so it is at
        // least as big as either upstream link.
        assert!(dia("C-D") >= dia("A-C"));
        assert!(dia("C-D") >= dia("B-C"));
        assert!(dia("D-O") >= dia("C-D"));
        for l in &d.links {
            assert!(l.capacity_m3s >= l.flow_m3s, "{} must carry its flow", l.id);
        }
    }

    #[test]
    fn flow_accumulates_to_the_outfall() {
        let std = Std::from_set(&set()).unwrap();
        let d = design(&DrainageInputs::reference(), &std).unwrap();
        let q_each: f64 = DrainageInputs::reference()
            .catchments
            .iter()
            .map(|c| rational_m3s(c.c, std.idf.intensity_mm_h(10.0), c.area_ha))
            .sum();
        assert!((d.outfall_peak_m3s - q_each).abs() < 1e-9);
    }

    #[test]
    fn boq_total_equals_sum_and_reports_per_ha() {
        let r = build(&DrainageInputs::reference(), &set(), today()).unwrap();
        let sum: f64 = r.boq.lines.iter().map(|l| l.cost).sum();
        assert!((r.boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        assert!(
            (r.boq.cost_per_main_unit - tpt_civil_boq::round2(r.boq.total / 10.0)).abs() < 1e-9
        );
    }

    #[test]
    fn rejects_bad_inputs_with_typed_errors() {
        let mut bad = DrainageInputs::reference();
        bad.catchments[0].c = 1.5;
        assert!(matches!(
            build(&bad, &set(), today()),
            Err(DrainageError::Validation(_))
        ));
        let mut unknown = DrainageInputs::reference();
        unknown.catchments[0].node = "Z".into();
        assert!(matches!(
            build(&unknown, &set(), today()),
            Err(DrainageError::UnknownCatchmentNode(_))
        ));
        let mut none = DrainageInputs::reference();
        for c in &mut none.catchments {
            c.area_ha = 0.0;
        }
        assert!(matches!(
            build(&none, &set(), today()),
            Err(DrainageError::NoCatchment)
        ));
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&DrainageInputs::reference(), &set(), today()).unwrap();
        let b = build(&DrainageInputs::reference(), &set(), today()).unwrap();
        assert_eq!(a.design, b.design);
        assert_eq!(a.boq, b.boq);
    }
}
