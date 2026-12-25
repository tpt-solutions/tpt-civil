//! Concept-level culverts, weirs and a small dam (spec Phase 5). Three assets share one standards
//! file, one BOQ and one report:
//!
//! - culvert: single circular concrete barrel sized by headwater ([`culvert`]);
//! - weir: sharp-crested weir crest length by the Francis formula ([`weir`]);
//! - dam: lumped embankment with a spillway whose head comes from the design flood ([`dam`]).
//!
//! Concept level only. Every coefficient is a project assumption to be checked against its
//! reference before use.

pub mod culvert;
pub mod dam;
pub mod input_file;
pub mod weir;

use std::collections::BTreeMap;

use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::ValidationError;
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

/// Standard concrete culvert barrel sizes, mm, ascending. Each has a rate key.
pub const CULVERT_MM: [u32; 8] = [450, 600, 750, 900, 1050, 1200, 1350, 1500];
const CULVERT_RATE_KEYS: [&str; 8] = [
    "rate_culvert_per_m_450",
    "rate_culvert_per_m_600",
    "rate_culvert_per_m_750",
    "rate_culvert_per_m_900",
    "rate_culvert_per_m_1050",
    "rate_culvert_per_m_1200",
    "rate_culvert_per_m_1350",
    "rate_culvert_per_m_1500",
];

pub const NOT_CHECKED: [&str; 10] = [
    "Hydrology: design flows and flood peaks are inputs, not derived from rainfall",
    "Partly full flow, submerged outlet, tailwater from a channel model, and sediment",
    "Culvert scour, outlet and inlet protection, and fish passage",
    "Weir approach velocity, submergence and nappe effects",
    "Dam safety: embankment stability, seepage, settlement, spillway energy dissipation",
    "Dam break and downstream consequence classification",
    "Foundation investigation, borrow material and compaction specification",
    "Freeboard and crest width are placeholders pending dam safety review",
    "Consents (dam safety, water permits) and land requirements",
    "Coefficients are project assumptions, not checked against the applicable culvert and dam safety references",
];

pub const CAVEAT: &str =
    "Concept-level estimate for option comparison and cost planning. Not a design. Flows and \
hydraulic coefficients are project assumptions, the dam is a lumped embankment, and rates are \
indicative. A qualified dam safety and hydraulic engineer must check every value before use.";

#[derive(Debug, Error)]
pub enum DamCulvertError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error(transparent)]
    Dam(#[from] dam::DamError),
    #[error("no standard culvert size meets the headwater limit of {max_headwater_m} m at {flow_m3s:.2} m3/s")]
    NoCulvertSize { flow_m3s: f64, max_headwater_m: f64 },
    #[error("internal check failed: {0}")]
    Internal(&'static str),
}

/// Typed standards for the three assets.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub culvert: culvert::Coeffs,
    pub weir_coeff: f64,
    pub dam: dam::Geometry,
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
            culvert: culvert::Coeffs {
                orifice_cd: set.value("culvert_orifice_cd")?,
                weir_cw: set.value("culvert_weir_cw")?,
                transition_hd: set.value("culvert_transition_hd")?,
                entrance_ke: set.value("culvert_entrance_ke")?,
                manning_n: set.value("culvert_manning_n")?,
                max_velocity_ms: set.value("culvert_max_velocity_ms")?,
            },
            weir_coeff: set.value("weir_francis_coeff")?,
            dam: dam::Geometry {
                upstream_slope: set.value("dam_upstream_slope")?,
                downstream_slope: set.value("dam_downstream_slope")?,
                crest_width_m: set.value("dam_crest_width_m")?,
                freeboard_m: set.value("dam_freeboard_m")?,
            },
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

/// Everything that defines the three assets.
#[derive(Debug, Clone, PartialEq)]
pub struct AssetInputs {
    pub name: String,
    pub culvert: culvert::Input,
    pub weir: weir::Input,
    pub dam: dam::Input,
}

impl AssetInputs {
    /// Reference assets: a 2 m³/s road culvert, a 50 m³/s weir and a 120 m³/s design flood dam.
    /// Synthetic values only.
    pub fn reference() -> Self {
        AssetInputs {
            name: "Reference culvert, weir and dam (synthetic)".into(),
            culvert: culvert::Input {
                flow_m3s: 2.0,
                length_m: 30.0,
                slope: 0.01,
                tailwater_m: 0.5,
                max_headwater_m: 2.0,
            },
            weir: weir::Input {
                flow_m3s: 50.0,
                design_head_m: 1.5,
                contractions: 2,
            },
            dam: dam::Input {
                spillway_length_m: 40.0,
                contractions: 2,
                design_flood_m3s: 120.0,
                fsl_m: 100.0,
                foundation_m: 90.0,
                crest_length_m: 250.0,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub culvert: culvert::CulvertDesign,
    pub weir: weir::Design,
    pub dam: dam::Design,
    pub warnings: Vec<String>,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// The steps behind each asset's sizing, with the inputs substituted in (for `--explain`).
fn formulas(inputs: &AssetInputs, std: &Std, d: &Design) -> Vec<Formula> {
    let c = &inputs.culvert;
    let cc = &std.culvert;
    let k = &d.culvert;
    let w = &inputs.weir;
    let dm = &inputs.dam;
    let g = &std.dam;
    let contractions = f64::from(w.contractions);
    let dam_head = weir::head_for_flow_m(
        dm.design_flood_m3s,
        dm.spillway_length_m,
        dm.contractions,
        std.weir_coeff,
    );
    vec![
        Formula::new(
            "culvert barrel (m)",
            format!(
                "smallest catalogue D with headwater <= {:.2} and velocity <= {:.1}: D {:.3}; velocity Q {:.2} / (pi D^2/4) = {:.2} m/s",
                c.max_headwater_m, cc.max_velocity_ms, k.diameter_m, c.flow_m3s, k.velocity_ms
            ),
        ),
        Formula::new(
            "culvert inlet headwater, simplified weir/orifice model (m)",
            format!(
                "weir: (Q {:.2} / (Cw {:.2} x D {:.3}))^(2/3) = {:.3}; orifice if weir/D > {:.2}: D/2 + V^2/(2g), with Cd {:.2}; governs as used = {:.3}",
                c.flow_m3s, cc.weir_cw, k.diameter_m, k.inlet_hw_m, cc.transition_hd, cc.orifice_cd, k.inlet_hw_m
            ),
        ),
        Formula::new(
            "culvert outlet headwater (m)",
            format!(
                "max(tailwater {:.2}, D {:.3}) - fall (slope {:.4} x length {:.2}) + friction (length x (Q n / (A R^(2/3)))^2) + (1 + Ke {:.2}) V^2/(2g) = {:.3}",
                c.tailwater_m, k.diameter_m, c.slope, c.length_m, cc.entrance_ke, k.outlet_hw_m
            ),
        ),
        Formula::new(
            "culvert headwater used (m)",
            format!(
                "max(inlet {:.3}, outlet {:.3}) = {:.3}; control: {}",
                k.inlet_hw_m,
                k.outlet_hw_m,
                k.headwater_m,
                match k.control {
                    culvert::Control::Inlet => "inlet",
                    culvert::Control::Outlet => "outlet",
                }
            ),
        ),
        Formula::new(
            "weir crest length (m)",
            format!(
                "Q {:.2} / (C {:.2} x H^1.5 with H {:.2} = {:.3}) + 0.1 x contractions {:.0} x H = {:.3}; rounded up to 0.5 m = {:.1}",
                w.flow_m3s,
                std.weir_coeff,
                w.design_head_m,
                w.design_head_m.powf(1.5),
                contractions,
                d.weir.length_exact_m,
                d.weir.length_m
            ),
        ),
        Formula::new(
            "dam design flood head (m)",
            format!(
                "solve Q {:.2} = C {:.2} x (L {:.2} - 0.1 x n {} x H) x H^1.5 for H = {:.3}",
                dm.design_flood_m3s, std.weir_coeff, dm.spillway_length_m, dm.contractions, dam_head
            ),
        ),
        Formula::new(
            "dam crest level (m)",
            format!(
                "FSL {:.2} + head {:.3} + freeboard {:.2} = {:.3}",
                dm.fsl_m, dam_head, g.freeboard_m, d.dam.design_head_m + dm.fsl_m + g.freeboard_m
            ),
        ),
        Formula::new(
            "dam height (m)",
            format!("crest level {:.3} - foundation {:.2} = {:.3}", d.dam.design_head_m + dm.fsl_m + g.freeboard_m, dm.foundation_m, d.dam.height_m),
        ),
        Formula::new(
            "dam section area (m2)",
            format!(
                "height {:.3} x crest width {:.2} + height^2 x (upstream {:.2} + downstream {:.2}) / 2 = {:.3}",
                d.dam.height_m, g.crest_width_m, g.upstream_slope, g.downstream_slope, d.dam.section_area_m2
            ),
        ),
        Formula::new(
            "dam volume (m3)",
            format!("section area {:.3} x crest length {:.2} = {:.3}", d.dam.section_area_m2, dm.crest_length_m, d.dam.volume_m3),
        ),
    ]
}

pub fn design(inputs: &AssetInputs, std: &Std) -> Result<Design, DamCulvertError> {
    culvert::check_input(&inputs.culvert)?;
    let catalogue_m: Vec<f64> = CULVERT_MM.iter().map(|&mm| mm as f64 / 1000.0).collect();
    let culvert = culvert::size(&inputs.culvert, &std.culvert, &catalogue_m).ok_or(
        DamCulvertError::NoCulvertSize {
            flow_m3s: inputs.culvert.flow_m3s,
            max_headwater_m: inputs.culvert.max_headwater_m,
        },
    )?;
    let weir = weir::design(&inputs.weir, std.weir_coeff)?;
    let dam = dam::design(&inputs.dam, &std.dam, std.weir_coeff)?;
    let mut d = Design {
        culvert,
        weir,
        dam,
        warnings: Vec::new(),
        formulas: Vec::new(),
    };
    d.formulas = formulas(inputs, std, &d);
    Ok(d)
}

/// Indicative BOQ. Main quantity is total linear length (culvert barrel, weir and spillway
/// crests) in metres.
pub fn boq(inputs: &AssetInputs, d: &Design, std: &Std) -> Result<Boq, DamCulvertError> {
    let k = CULVERT_MM
        .iter()
        .position(|&mm| mm == (d.culvert.diameter_m * 1000.0).round() as u32)
        .ok_or(DamCulvertError::Internal(
            "culvert size is not in the catalogue",
        ))?;
    let inputs_boq = vec![
        BoqInput {
            item: format!("Culvert barrel DN{}", CULVERT_MM[k]),
            quantity: inputs.culvert.length_m,
            unit: "m",
            rate_key: CULVERT_RATE_KEYS[k],
        },
        BoqInput {
            item: "Culvert headwalls and wingwalls".into(),
            quantity: 2.0,
            unit: "each",
            rate_key: "rate_culvert_headwall_each",
        },
        BoqInput {
            item: "Weir crest".into(),
            quantity: d.weir.length_m,
            unit: "m",
            rate_key: "rate_spillway_per_m",
        },
        BoqInput {
            item: "Dam spillway crest".into(),
            quantity: d.dam.spillway_length_m,
            unit: "m",
            rate_key: "rate_spillway_per_m",
        },
        BoqInput {
            item: "Dam embankment fill".into(),
            quantity: d.dam.volume_m3,
            unit: "m3",
            rate_key: "rate_embankment_per_m3",
        },
    ];
    let main = inputs.culvert.length_m + d.weir.length_m + d.dam.spillway_length_m;
    Ok(build_boq(&inputs_boq, std, main, "m")?)
}

/// The BOQ total split by asset, so one of the three (for example the culvert) can be taken into
/// a corridor without the dam and weir. The parts sum to the BOQ total, to 2 dp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AssetSplit {
    pub culvert: f64,
    pub weir: f64,
    pub dam: f64,
}

/// Sums BOQ line costs by the asset each line belongs to, from the line's item name.
pub fn asset_split(boq: &Boq) -> AssetSplit {
    let mut s = AssetSplit {
        culvert: 0.0,
        weir: 0.0,
        dam: 0.0,
    };
    for l in &boq.lines {
        if l.item.starts_with("Culvert") {
            s.culvert += l.cost;
        } else if l.item.starts_with("Weir") {
            s.weir += l.cost;
        } else if l.item.starts_with("Dam") {
            s.dam += l.cost;
        }
    }
    s.culvert = tpt_civil_boq::round2(s.culvert);
    s.weir = tpt_civil_boq::round2(s.weir);
    s.dam = tpt_civil_boq::round2(s.dam);
    s
}

#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    pub standards_name: String,
    pub design: Design,
    /// The culvert barrel length from the inputs, in metres (the corridor reads it back).
    pub culvert_length_m: f64,
    pub boq: Boq,
    pub warnings: Vec<String>,
}

pub fn build(
    inputs: &AssetInputs,
    set: &StandardsSet,
    today: Date,
) -> Result<Report, DamCulvertError> {
    let std = Std::from_set(set)?;
    let design = design(inputs, &std)?;
    let boq = boq(inputs, &design, &std)?;
    let mut warnings = review_warnings(set, today);
    if design.culvert.velocity_ms > std.culvert.max_velocity_ms {
        warnings.push(format!(
            "culvert velocity {:.2} m/s is above the limit",
            design.culvert.velocity_ms
        ));
    }
    if design.dam.height_m > 30.0 {
        warnings.push(format!(
            "dam height {:.1} m is over 30 m: dam safety classification is needed",
            design.dam.height_m
        ));
    }
    Ok(Report {
        name: inputs.name.clone(),
        standards_name: set.meta_text("name").unwrap_or("").to_string(),
        culvert_length_m: inputs.culvert.length_m,
        design,
        boq,
        warnings,
    })
}

pub fn to_json(r: &Report) -> Value {
    let c = &r.design.culvert;
    let w = &r.design.weir;
    let d = &r.design.dam;
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "assets": r.name,
        "standards": r.standards_name,
        "culvert": {
            "diameter_m": c.diameter_m,
            "headwater_m": c.headwater_m,
            "inlet_control_hw_m": c.inlet_hw_m,
            "length_m": r.culvert_length_m,
            "outlet_control_hw_m": c.outlet_hw_m,
            "control": match c.control { culvert::Control::Inlet => "inlet", culvert::Control::Outlet => "outlet" },
            "velocity_ms": c.velocity_ms,
        },
        "weir": {
            "design_head_m": w.design_head_m,
            "length_exact_m": w.length_exact_m,
            "length_m": w.length_m,
        },
        "dam": {
            "design_head_m": d.design_head_m,
            "crest_level_m": d.crest_level_m,
            "height_m": d.height_m,
            "section_area_m2": d.section_area_m2,
            "volume_m3": d.volume_m3,
            "spillway_length_m": d.spillway_length_m,
        },
        "boq": {
            "lines": r.boq.lines.iter().map(|l| json!({
                "item": l.item, "quantity": l.quantity, "unit": l.unit,
                "rate": l.rate, "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": r.boq.currency_label, "total": r.boq.total,
            "cost_per_m": r.boq.cost_per_main_unit,
            "by_asset": {
                "culvert": asset_split(&r.boq).culvert,
                "weir": asset_split(&r.boq).weir,
                "dam": asset_split(&r.boq).dam,
            },
        },
        "warnings": r.warnings,
    })
}

pub fn to_text(r: &Report) -> String {
    let c = &r.design.culvert;
    let w = &r.design.weir;
    let d = &r.design.dam;
    let control = match c.control {
        culvert::Control::Inlet => "inlet control",
        culvert::Control::Outlet => "outlet control",
    };
    let mut s = format!(
        "CULVERT, WEIR AND DAM: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n",
        r.name
    );
    s.push_str(&format!(
        "Culvert: one {:.0} mm barrel, headwater {:.2} m ({control}), velocity {:.2} m/s\n",
        c.diameter_m * 1000.0,
        c.headwater_m,
        c.velocity_ms
    ));
    s.push_str(&format!(
        "  inlet-control HW {:.2} m, outlet-control HW {:.2} m\n",
        c.inlet_hw_m, c.outlet_hw_m
    ));
    s.push_str(&format!(
        "Weir: crest {:.1} m (exact {:.2} m) at design head {:.2} m\n",
        w.length_m, w.length_exact_m, w.design_head_m
    ));
    s.push_str(&format!(
        "Dam: crest level {:.2} m, height {:.2} m, spillway {:.1} m at head {:.2} m\n",
        d.crest_level_m, d.height_m, d.spillway_length_m, d.design_head_m
    ));
    s.push_str(&format!(
        "  section {:.1} m2, embankment volume {:.0} m3\n\n",
        d.section_area_m2, d.volume_m3
    ));
    s.push_str(&format!("Indicative BOQ ({})\n", r.boq.currency_label));
    s.push_str(&format!("{}\n", r.boq));
    let split = asset_split(&r.boq);
    s.push_str(&format!(
        "By asset: culvert {:.2}, weir {:.2}, dam {:.2}\n\n",
        split.culvert, split.weir, split.dam
    ));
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
    fn reference_culvert_is_900_mm_with_inlet_control() {
        let r = build(&AssetInputs::reference(), &set(), today()).unwrap();
        assert!((r.design.culvert.diameter_m - 0.9).abs() < 1e-12);
        assert_eq!(r.design.culvert.control, culvert::Control::Inlet);
    }

    #[test]
    fn reference_weir_length_is_the_francis_length_rounded_up() {
        let r = build(&AssetInputs::reference(), &set(), today()).unwrap();
        assert!((r.design.weir.length_exact_m - 15.091).abs() < 1e-3);
        assert_eq!(r.design.weir.length_m, 15.5);
    }

    #[test]
    fn boq_total_equals_sum_and_main_quantity_is_total_linear_length() {
        let r = build(&AssetInputs::reference(), &set(), today()).unwrap();
        let sum: f64 = r.boq.lines.iter().map(|l| l.cost).sum();
        assert!((r.boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        // 30 m culvert + 15.5 m weir + 40 m spillway.
        assert!(
            (r.boq.cost_per_main_unit - tpt_civil_boq::round2(r.boq.total / 85.5)).abs() < 1e-9
        );
    }

    #[test]
    fn asset_split_adds_up_to_the_boq_total() {
        let r = build(&AssetInputs::reference(), &set(), today()).unwrap();
        let s = asset_split(&r.boq);
        let sum = tpt_civil_boq::round2(s.culvert + s.weir + s.dam);
        assert!(
            (sum - r.boq.total).abs() < 0.011,
            "{sum} vs {}",
            r.boq.total
        );
        // The culvert is the barrel plus headwalls only.
        assert!((s.culvert - 47400.0).abs() < 1e-6);
    }

    #[test]
    fn rejects_bad_inputs_and_unsizable_culverts() {
        let mut bad = AssetInputs::reference();
        bad.culvert.slope = 2.0;
        assert!(matches!(
            build(&bad, &set(), today()),
            Err(DamCulvertError::Validation(_))
        ));
        let mut huge = AssetInputs::reference();
        huge.culvert.flow_m3s = 500.0;
        assert!(matches!(
            build(&huge, &set(), today()),
            Err(DamCulvertError::NoCulvertSize { .. })
        ));
        let mut shallow = AssetInputs::reference();
        shallow.dam.foundation_m = 200.0;
        assert!(matches!(
            build(&shallow, &set(), today()),
            Err(DamCulvertError::Dam(_))
        ));
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&AssetInputs::reference(), &set(), today()).unwrap();
        let b = build(&AssetInputs::reference(), &set(), today()).unwrap();
        assert_eq!(a.design, b.design);
        assert_eq!(a.boq, b.boq);
    }
}
