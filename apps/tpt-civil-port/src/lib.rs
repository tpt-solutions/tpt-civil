//! Concept-level wharf (spec Phase 7): a pile grid under a rectangular deck, fender units along
//! the berth face, in-situ dredging to design depth plus overdredge over the apron footprint, and
//! an indicative BOQ.
//!
//! Simplifications (listed in every report): piles on a regular grid with edge piles at the deck
//! edges; pile length is an input, not derived from the soil; no berthing, mooring, wave or
//! vessel loads; deck is a solid slab. Concept level only.

pub mod input_file;
use std::collections::BTreeMap;

use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::check_range;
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

pub const NOT_CHECKED: [&str; 10] = [
    "Berthing energy, vessel size, mooring loads and fender energy absorption",
    "Wave, current, tide and storm loads on the piles and deck",
    "Geotechnical design: pile capacity, lateral load, embedment and settlement",
    "Pile material, corrosion protection and durability in marine exposure",
    "Deck structural design, reinforcement and crane or container loads",
    "Dredge side slopes, sediment quality, disposal and the dredge method",
    "Navigation channel, turning basin and under-keel clearance",
    "Consents (coastal permits, marine works) and environmental effects",
    "Rates are placeholders and are not a tender price",
    "Land-side works, services and utilities",
];

pub const CAVEAT: &str =
    "Concept-level wharf estimate for option comparison and cost planning. Not a design. Pile \
spacing, pile length, fender spacing and dredge depth are project inputs, no marine or \
geotechnical loads are applied, and rates are indicative. A qualified marine and geotechnical \
engineer must design and check the wharf before use.";

#[derive(Debug, Error)]
pub enum PortError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error("pile spacing must not exceed the deck dimension it crosses")]
    SpacingTooLarge,
}

/// Typed standards and rates.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub overdredge_m: f64,
    pub apron_margin_m: f64,
    pub fender_spacing_m: f64,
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
            overdredge_m: set.value("dredge_overdredge_m")?,
            apron_margin_m: set.value("dredge_apron_margin_m")?,
            fender_spacing_m: set.value("fender_spacing_m")?,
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

/// Everything that defines the wharf. Dimensions in metres.
#[derive(Debug, Clone, PartialEq)]
pub struct WharfInputs {
    pub name: String,
    /// Berth length along the face, m.
    pub length_m: f64,
    /// Deck width from the face to the landward edge, m.
    pub width_m: f64,
    pub deck_thickness_m: f64,
    /// Pile spacing along the face and across the deck, m.
    pub pile_spacing_long_m: f64,
    pub pile_spacing_across_m: f64,
    /// Pile length from deck soffit to toe, m.
    pub pile_length_m: f64,
    /// Design depth below chart datum at the berth, m.
    pub dredge_depth_m: f64,
    /// Existing seabed depth below chart datum, m. Dredging is the cut below this.
    pub seabed_m: f64,
}

impl WharfInputs {
    /// Reference wharf: 200 m long by 25 m wide, piles at 5 m, 25 m piles, 8 m dredge. Synthetic.
    pub fn reference() -> Self {
        WharfInputs {
            name: "Reference wharf (synthetic)".into(),
            length_m: 200.0,
            width_m: 25.0,
            deck_thickness_m: 0.6,
            pile_spacing_long_m: 5.0,
            pile_spacing_across_m: 5.0,
            pile_length_m: 25.0,
            dredge_depth_m: 8.0,
            seabed_m: 4.0,
        }
    }

    pub fn validate(&self) -> Result<(), PortError> {
        check_range("length_m", self.length_m, 10.0, 5000.0)?;
        check_range("width_m", self.width_m, 5.0, 500.0)?;
        check_range("deck_thickness_m", self.deck_thickness_m, 0.2, 3.0)?;
        check_range("pile_spacing_long_m", self.pile_spacing_long_m, 1.0, 50.0)?;
        check_range(
            "pile_spacing_across_m",
            self.pile_spacing_across_m,
            1.0,
            50.0,
        )?;
        check_range("pile_length_m", self.pile_length_m, 1.0, 150.0)?;
        check_range("dredge_depth_m", self.dredge_depth_m, 0.0, 60.0)?;
        if self.pile_spacing_long_m > self.length_m || self.pile_spacing_across_m > self.width_m {
            return Err(PortError::SpacingTooLarge);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub deck_area_m2: f64,
    pub deck_volume_m3: f64,
    pub piles_long: usize,
    pub piles_across: usize,
    pub pile_count: usize,
    pub pile_total_length_m: f64,
    pub fenders: usize,
    pub dredge_area_m2: f64,
    pub dredge_depth_m: f64,
    pub dredge_volume_m3: f64,
    pub warnings: Vec<String>,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// Grid count along a dimension: one pile at each end and one per spacing in between.
pub fn grid_count(length_m: f64, spacing_m: f64) -> usize {
    (length_m / spacing_m).ceil() as usize + 1
}

pub fn design(inputs: &WharfInputs, std: &Std) -> Result<Design, PortError> {
    inputs.validate()?;
    let (l, w) = (inputs.length_m, inputs.width_m);
    let nx = grid_count(l, inputs.pile_spacing_long_m);
    let ny = grid_count(w, inputs.pile_spacing_across_m);
    let pile_count = nx * ny;
    // Cut is from the existing seabed down to the design depth, plus overdredge. No cut, no overdredge.
    let cut = (inputs.dredge_depth_m - inputs.seabed_m).max(0.0);
    let depth = if cut > 0.0 {
        cut + std.overdredge_m
    } else {
        0.0
    };
    let dredge_w = l + 2.0 * std.apron_margin_m;
    let dredge_d = w + 2.0 * std.apron_margin_m;
    let dredge_area = dredge_w * dredge_d;
    let fenders = (l / std.fender_spacing_m).floor() as usize + 1;
    let mut warnings = Vec::new();
    if cut <= 0.0 {
        warnings.push(format!(
            "existing seabed at {:.1} m already meets the {:.1} m design depth: no dredging quantity",
            inputs.seabed_m, inputs.dredge_depth_m
        ));
    }
    let formulas = vec![
        Formula::new(
            "grid along the wharf (piles)",
            format!(
                "ceil(length {l:.2} / spacing {:.2}) + 1 = {nx}; across: ceil(width {w:.2} / spacing {:.2}) + 1 = {ny}",
                inputs.pile_spacing_long_m, inputs.pile_spacing_across_m
            ),
        ),
        Formula::new(
            "pile count (each)",
            format!("{nx} x {ny} = {pile_count}"),
        ),
        Formula::new(
            "pile total length (m)",
            format!("{pile_count} piles x pile length {:.2} = {:.2}", inputs.pile_length_m, pile_count as f64 * inputs.pile_length_m),
        ),
        Formula::new(
            "deck area (m2)",
            format!("length {l:.2} x width {w:.2} = {:.3}", l * w),
        ),
        Formula::new(
            "deck concrete (m3)",
            format!("deck area {:.3} x thickness {:.2} = {:.3}", l * w, inputs.deck_thickness_m, l * w * inputs.deck_thickness_m),
        ),
        Formula::new(
            "fenders (each)",
            format!("floor(length {l:.2} / fender spacing {:.2}) + 1 = {fenders}", std.fender_spacing_m),
        ),
        Formula::new(
            "dredge depth below seabed (m)",
            format!(
                "design depth {:.2} - seabed {:.2} = cut {cut:.3}; cut + overdredge {:.2} = {depth:.3} (0 if no cut)",
                inputs.dredge_depth_m, inputs.seabed_m, std.overdredge_m
            ),
        ),
        Formula::new(
            "dredge volume (m3)",
            format!(
                "(length {l:.2} + 2 x apron margin {:.2}) x (width {w:.2} + 2 x apron margin {:.2}) = {dredge_area:.3} m2; x depth {depth:.3} = {:.3}",
                std.apron_margin_m, std.apron_margin_m, dredge_area * depth
            ),
        ),
    ];
    Ok(Design {
        formulas,
        deck_area_m2: l * w,
        deck_volume_m3: l * w * inputs.deck_thickness_m,
        piles_long: nx,
        piles_across: ny,
        pile_count,
        pile_total_length_m: pile_count as f64 * inputs.pile_length_m,
        fenders,
        dredge_area_m2: dredge_area,
        dredge_depth_m: depth,
        dredge_volume_m3: dredge_area * depth,
        warnings,
    })
}

/// Indicative BOQ. Main quantity is the deck area in m².
pub fn boq(d: &Design, std: &Std) -> Result<Boq, PortError> {
    let inputs = [
        BoqInput {
            item: "Marine piles (length)".into(),
            quantity: d.pile_total_length_m,
            unit: "m",
            rate_key: "rate_pile_per_m",
        },
        BoqInput {
            item: "Deck concrete".into(),
            quantity: d.deck_volume_m3,
            unit: "m3",
            rate_key: "rate_deck_concrete_per_m3",
        },
        BoqInput {
            item: "Fender units".into(),
            quantity: d.fenders as f64,
            unit: "each",
            rate_key: "rate_fender_each",
        },
        BoqInput {
            item: "Dredging, in situ (incl. overdredge)".into(),
            quantity: d.dredge_volume_m3,
            unit: "m3",
            rate_key: "rate_dredging_per_m3",
        },
    ];
    Ok(build_boq(&inputs, std, d.deck_area_m2, "m2")?)
}

#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    pub standards_name: String,
    pub inputs: WharfInputs,
    pub design: Design,
    pub boq: Boq,
    pub warnings: Vec<String>,
}

pub fn build(inputs: &WharfInputs, set: &StandardsSet, today: Date) -> Result<Report, PortError> {
    let std = Std::from_set(set)?;
    let design = design(inputs, &std)?;
    let boq = boq(&design, &std)?;
    let mut warnings = review_warnings(set, today);
    warnings.extend(design.warnings.iter().cloned());
    Ok(Report {
        name: inputs.name.clone(),
        standards_name: set.meta_text("name").unwrap_or("").to_string(),
        inputs: inputs.clone(),
        design,
        boq,
        warnings,
    })
}

pub fn to_json(r: &Report) -> Value {
    let d = &r.design;
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "wharf": r.name,
        "standards": r.standards_name,
        "deck": {
            "length_m": r.inputs.length_m, "width_m": r.inputs.width_m,
            "thickness_m": r.inputs.deck_thickness_m,
            "area_m2": d.deck_area_m2, "volume_m3": d.deck_volume_m3,
        },
        "piles": {
            "grid_long": d.piles_long, "grid_across": d.piles_across,
            "count": d.pile_count, "length_m": r.inputs.pile_length_m,
            "total_length_m": d.pile_total_length_m,
        },
        "fenders": d.fenders,
        "dredging": {
            "design_depth_m": r.inputs.dredge_depth_m,
            "depth_with_overdredge_m": d.dredge_depth_m,
            "area_m2": d.dredge_area_m2, "volume_m3": d.dredge_volume_m3,
        },
        "boq": {
            "lines": r.boq.lines.iter().map(|l| json!({
                "item": l.item, "quantity": l.quantity, "unit": l.unit,
                "rate": l.rate, "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": r.boq.currency_label, "total": r.boq.total,
            "cost_per_m2": r.boq.cost_per_main_unit,
        },
        "warnings": r.warnings,
    })
}

pub fn to_text(r: &Report) -> String {
    let d = &r.design;
    let mut s = format!("WHARF: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n", r.name);
    s.push_str(&format!(
        "Deck {:.0} x {:.0} m, {:.2} m thick: {:.0} m2, {:.0} m3\n",
        r.inputs.length_m,
        r.inputs.width_m,
        r.inputs.deck_thickness_m,
        d.deck_area_m2,
        d.deck_volume_m3
    ));
    s.push_str(&format!(
        "Piles: {} x {} grid = {} piles, {:.0} m of {:.0} m piles\n",
        d.piles_long, d.piles_across, d.pile_count, d.pile_total_length_m, r.inputs.pile_length_m
    ));
    s.push_str(&format!("Fender units: {}\n", d.fenders));
    s.push_str(&format!(
        "Dredging: {:.0} m2, cut {:.1} m (incl. overdredge): {:.0} m3\n\n",
        d.dredge_area_m2, d.dredge_depth_m, d.dredge_volume_m3
    ));
    s.push_str(&format!("Indicative BOQ ({})\n", r.boq.currency_label));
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

    fn std() -> Std {
        Std::from_set(&set()).unwrap()
    }

    #[test]
    fn grid_counts_include_both_edges() {
        // 200 m at 5 m spacing: 40 gaps, 41 piles. 25 m at 5 m: 5 gaps, 6 piles (ceil of 5 = 5).
        assert_eq!(grid_count(200.0, 5.0), 41);
        assert_eq!(grid_count(25.0, 5.0), 6);
        // Non-multiple: 22 m at 5 m: ceil(4.4) = 5 gaps, 6 piles, last gap shorter.
        assert_eq!(grid_count(22.0, 5.0), 6);
    }

    #[test]
    fn reference_quantities_hand_calculated() {
        let d = design(&WharfInputs::reference(), &std()).unwrap();
        // Deck 200 × 25 = 5000 m²; × 0.6 m = 3000 m³.
        assert!((d.deck_area_m2 - 5000.0).abs() < 1e-9);
        assert!((d.deck_volume_m3 - 3000.0).abs() < 1e-9);
        // 41 × 6 = 246 piles × 25 m = 6150 m.
        assert_eq!(d.pile_count, 246);
        assert!((d.pile_total_length_m - 6150.0).abs() < 1e-9);
        // Fenders at 12 m: floor(200/12) + 1 = 17.
        assert_eq!(d.fenders, 17);
        // Footprint (200 + 40) × (25 + 40) = 15 600 m². Cut 8 − 4 = 4 m, plus 0.5 m overdredge = 4.5 m.
        // Volume 15 600 × 4.5 = 70 200 m³.
        assert!((d.dredge_area_m2 - 15_600.0).abs() < 1e-9);
        assert!((d.dredge_depth_m - 4.5).abs() < 1e-12);
        assert!((d.dredge_volume_m3 - 70_200.0).abs() < 1e-6);
    }

    #[test]
    fn spacing_larger_than_deck_is_rejected() {
        let mut inputs = WharfInputs::reference();
        inputs.pile_spacing_across_m = 30.0;
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(PortError::SpacingTooLarge)
        ));
    }

    #[test]
    fn boq_total_equals_sum_and_reports_per_m2() {
        let r = build(&WharfInputs::reference(), &set(), today()).unwrap();
        let sum: f64 = r.boq.lines.iter().map(|l| l.cost).sum();
        assert!((r.boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        assert!(
            (r.boq.cost_per_main_unit - tpt_civil_boq::round2(r.boq.total / 5000.0)).abs() < 1e-9
        );
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&WharfInputs::reference(), &set(), today()).unwrap();
        let b = build(&WharfInputs::reference(), &set(), today()).unwrap();
        assert_eq!(a.design, b.design);
        assert_eq!(a.boq, b.boq);
    }
}
