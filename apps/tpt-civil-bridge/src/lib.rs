//! Concept-level road bridge (spec Phase 3): span arrangement, superstructure type, substructure
//! (piers, abutments, foundations), bearings and expansion joints, and an indicative BOQ.
//!
//! Composition is plain function calls in dependency order (spec 4.4):
//!   span -> superstructure -> substructure -> bearings -> BOQ.
//! Concept level only. Loads, stability, bearing capacity, seismic and durability are NOT checked.

pub mod input_file;
use std::collections::BTreeMap;
use std::f64::consts::PI;

use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::{check_choice, check_range};
use tpt_civil_core::ValidationError;
use tpt_civil_standards::{review_warnings, Date, Formula, StandardsError, StandardsSet};

/// Concept standards, compiled in so the model is deterministic.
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

pub const NOT_CHECKED: [&str; 9] = [
    "Live and dead loads and load combinations (the regional bridge loading code is not yet applied)",
    "Structural analysis, member sizing and prestress",
    "Bearing capacity, pile capacity and settlement of foundations",
    "Global and slope stability, scour and hydraulics",
    "Seismic design and ductility",
    "Durability, cover and corrosion protection",
    "Approach embankments, wingwalls and retaining at abutments (not quantified)",
    "Pylons and arch ribs (not quantified in this release)",
    "Construction staging, temporary works and falsework",
];

pub const CAVEAT: &str = "Concept-level bridge estimate for option comparison and cost planning. \
Not a structural design. Superstructure factors are rules of thumb; rates are indicative placeholders. \
A qualified structural engineer must check the design, loads and every quantity before use.";

#[derive(Debug, Error)]
pub enum BridgeError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error("{0}")]
    Span(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SuperType {
    Slab,
    Beam,
    Box,
    Truss,
    Arch,
    CableStayed,
}

impl SuperType {
    pub const NAMES: [&'static str; 6] = ["slab", "beam", "box", "truss", "arch", "cable"];

    pub fn as_str(self) -> &'static str {
        match self {
            SuperType::Slab => "slab",
            SuperType::Beam => "beam",
            SuperType::Box => "box",
            SuperType::Truss => "truss",
            SuperType::Arch => "arch",
            SuperType::CableStayed => "cable",
        }
    }

    pub fn parse(s: &str) -> Result<Self, ValidationError> {
        let name = check_choice("superstructure", s, &Self::NAMES)?;
        Ok(match name {
            "slab" => SuperType::Slab,
            "beam" => SuperType::Beam,
            "box" => SuperType::Box,
            "truss" => SuperType::Truss,
            "arch" => SuperType::Arch,
            _ => SuperType::CableStayed,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Foundation {
    Piles,
    Pads,
}

impl Foundation {
    pub fn parse(s: &str) -> Result<Self, ValidationError> {
        match check_choice("foundation", s, &["piles", "pads"])? {
            "piles" => Ok(Foundation::Piles),
            _ => Ok(Foundation::Pads),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Foundation::Piles => "piles",
            Foundation::Pads => "pads",
        }
    }
}

/// Everything that defines the bridge.
#[derive(Debug, Clone, PartialEq)]
pub struct BridgeInputs {
    pub name: String,
    pub superstructure: SuperType,
    pub span_lengths_m: Vec<f64>,
    pub skew_deg: f64,
    pub deck_width_m: f64,
    /// Soffit to ground (or water) level, metres.
    pub clearance_m: f64,
    pub column_width_m: f64,
    pub foundation: Foundation,
    pub pile_length_m: f64,
}

impl BridgeInputs {
    /// Range checks on the parts that do not depend on the standards. Span limits by type are
    /// checked in `span_info`, where the standards are available.
    pub fn validate(&self) -> Result<(), BridgeError> {
        if !(1..=12).contains(&self.span_lengths_m.len()) {
            return Err(BridgeError::Span(format!(
                "a bridge has 1 to 12 spans; got {}",
                self.span_lengths_m.len()
            )));
        }
        for &s in &self.span_lengths_m {
            check_range("span_m", s, 1.0, 500.0)?;
        }
        check_range("skew_deg", self.skew_deg, -45.0, 45.0)?;
        check_range("deck_width_m", self.deck_width_m, 4.0, 30.0)?;
        check_range("clearance_m", self.clearance_m, 0.0, 30.0)?;
        check_range("column_width_m", self.column_width_m, 0.6, 3.0)?;
        check_range("pile_length_m", self.pile_length_m, 3.0, 40.0)?;
        Ok(())
    }

    /// Reference bridge: 3-span precast beam bridge with piles. Synthetic, for golden outputs.
    pub fn reference_three_span_beam() -> Self {
        BridgeInputs {
            name: "Reference 3-span beam bridge (synthetic)".into(),
            superstructure: SuperType::Beam,
            span_lengths_m: vec![30.0, 40.0, 30.0],
            skew_deg: 0.0,
            deck_width_m: 10.5,
            clearance_m: 5.0,
            column_width_m: 1.2,
            foundation: Foundation::Piles,
            pile_length_m: 12.0,
        }
    }
}

/// Standards values for one superstructure type.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TypeStd {
    pub depth_ratio: f64,
    pub concrete_factor: f64,
    pub deck_slab_thickness_m: f64,
    pub steel_kg_per_m2: f64,
    pub span_min_m: f64,
    pub span_max_m: f64,
}

/// Typed standards for the bridge model.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub concrete_label: String,
    pub types: BTreeMap<SuperType, TypeStd>,
    pub columns_per_pier: f64,
    pub pier_cap_depth_m: f64,
    pub pier_cap_width_m: f64,
    pub abutment_wall_thickness_m: f64,
    pub pile_diameter_m: f64,
    pub pile_spacing_m: f64,
    pub pile_rows_per_support: f64,
    pub pad_thickness_m: f64,
    pub pad_margin_m: f64,
    pub bearing_spacing_m: f64,
    pub rebar_kg_per_m3: f64,
    pub rates: BTreeMap<String, f64>,
}

impl Std {
    pub fn from_set(set: &StandardsSet) -> Result<Self, StandardsError> {
        let mut types = BTreeMap::new();
        for t in [
            SuperType::Slab,
            SuperType::Beam,
            SuperType::Box,
            SuperType::Truss,
            SuperType::Arch,
            SuperType::CableStayed,
        ] {
            let p = t.as_str();
            types.insert(
                t,
                TypeStd {
                    depth_ratio: set.value(&format!("{p}_depth_ratio"))?,
                    concrete_factor: set.value(&format!("{p}_concrete_factor"))?,
                    deck_slab_thickness_m: set.value(&format!("{p}_deck_slab_thickness_m"))?,
                    steel_kg_per_m2: set.value(&format!("{p}_steel_kg_per_m2"))?,
                    span_min_m: set.value(&format!("{p}_span_min_m"))?,
                    span_max_m: set.value(&format!("{p}_span_max_m"))?,
                },
            );
        }
        let rates = set
            .values
            .keys()
            .filter(|k| k.starts_with("rate_"))
            .map(|k| Ok((k.clone(), set.value(k)?)))
            .collect::<Result<BTreeMap<_, _>, StandardsError>>()?;
        Ok(Std {
            currency_label: set.currency_label(),
            concrete_label: set
                .meta_text("concrete_grade")
                .ok_or_else(|| StandardsError::Missing {
                    key: "meta.concrete_grade".into(),
                })?
                .to_string(),
            types,
            columns_per_pier: set.value("column_per_pier")?,
            pier_cap_depth_m: set.value("pier_cap_depth_m")?,
            pier_cap_width_m: set.value("pier_cap_width_m")?,
            abutment_wall_thickness_m: set.value("abutment_wall_thickness_m")?,
            pile_diameter_m: set.value("pile_diameter_m")?,
            pile_spacing_m: set.value("pile_spacing_m")?,
            pile_rows_per_support: set.value("pile_rows_per_support")?,
            pad_thickness_m: set.value("pad_thickness_m")?,
            pad_margin_m: set.value("pad_margin_m")?,
            bearing_spacing_m: set.value("bearing_spacing_m")?,
            rebar_kg_per_m3: set.value("rebar_kg_per_m3_bridge")?,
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

/// Span arrangement (spec Phase 3: spans, total length, skew).
#[derive(Debug, Clone, PartialEq)]
pub struct SpanInfo {
    pub spans: usize,
    pub total_length_m: f64,
    pub max_span_m: f64,
    /// Supports: abutments plus interior piers.
    pub supports: usize,
    pub interior_piers: usize,
    /// Length of each support line along the skew: deck width / cos(skew).
    pub support_length_m: f64,
}

pub fn span_info(inputs: &BridgeInputs, std: &Std) -> Result<SpanInfo, BridgeError> {
    inputs.validate()?;
    let t = std.types[&inputs.superstructure];
    for (i, &s) in inputs.span_lengths_m.iter().enumerate() {
        if s < t.span_min_m || s > t.span_max_m {
            return Err(BridgeError::Span(format!(
                "span {} = {s} m is outside {} to {} m for a {} superstructure",
                i + 1,
                t.span_min_m,
                t.span_max_m,
                inputs.superstructure.as_str()
            )));
        }
    }
    let n = inputs.span_lengths_m.len();
    Ok(SpanInfo {
        spans: n,
        total_length_m: inputs.span_lengths_m.iter().sum(),
        max_span_m: inputs.span_lengths_m.iter().cloned().fold(0.0, f64::max),
        supports: n + 1,
        interior_piers: n - 1,
        support_length_m: inputs.deck_width_m / inputs.skew_deg.to_radians().cos(),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Superstructure {
    pub depth_m: f64,
    pub deck_area_m2: f64,
    pub concrete_m3: f64,
    pub steel_t: f64,
}

/// Depth from the longest span; concrete from depth and deck slab; steel per deck area.
pub fn superstructure(inputs: &BridgeInputs, span: &SpanInfo, std: &Std) -> Superstructure {
    let t = std.types[&inputs.superstructure];
    let depth = span.max_span_m / t.depth_ratio;
    let deck_area = span.total_length_m * inputs.deck_width_m;
    Superstructure {
        depth_m: depth,
        deck_area_m2: deck_area,
        concrete_m3: deck_area * (depth * t.concrete_factor + t.deck_slab_thickness_m),
        steel_t: deck_area * t.steel_kg_per_m2 / 1000.0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Substructure {
    pub pier_height_m: f64,
    pub piers: usize,
    pub abutments: usize,
    pub columns_m3: f64,
    pub caps_m3: f64,
    pub abutments_m3: f64,
    pub piles: usize,
    pub pile_length_total_m: f64,
    pub pile_concrete_m3: f64,
    pub pads_m3: f64,
    pub concrete_m3: f64,
    pub pier_formwork_m2: f64,
}

/// Piers and abutments from the clearance and the superstructure depth; foundations as piles or pads.
pub fn substructure(
    inputs: &BridgeInputs,
    span: &SpanInfo,
    sup: &Superstructure,
    std: &Std,
) -> Substructure {
    let height = inputs.clearance_m + sup.depth_m;
    let s = span.support_length_m;
    let w = inputs.column_width_m;
    let piers = span.interior_piers;
    let abutments = 2;

    let columns_m3 = piers as f64 * std.columns_per_pier * w * w * height;
    let caps_m3 = piers as f64 * s * std.pier_cap_width_m * std.pier_cap_depth_m;
    let abutments_m3 = abutments as f64 * s * height * std.abutment_wall_thickness_m;
    let pier_formwork_m2 = piers as f64 * std.columns_per_pier * 4.0 * w * height;

    let (piles, pile_length_total_m, pile_concrete_m3, pads_m3) = match inputs.foundation {
        Foundation::Piles => {
            let per_support =
                (std.pile_rows_per_support * (s / std.pile_spacing_m).ceil()) as usize;
            let n = per_support * span.supports;
            let total_len = n as f64 * inputs.pile_length_m;
            let area = PI * (std.pile_diameter_m / 2.0).powi(2);
            (n, total_len, n as f64 * area * inputs.pile_length_m, 0.0)
        }
        Foundation::Pads => {
            let area =
                (s + 2.0 * std.pad_margin_m) * (std.pier_cap_width_m + 2.0 * std.pad_margin_m);
            (
                0,
                0.0,
                0.0,
                span.supports as f64 * area * std.pad_thickness_m,
            )
        }
    };

    Substructure {
        pier_height_m: height,
        piers,
        abutments,
        columns_m3,
        caps_m3,
        abutments_m3,
        piles,
        pile_length_total_m,
        pile_concrete_m3,
        pads_m3,
        concrete_m3: columns_m3 + caps_m3 + abutments_m3 + pile_concrete_m3 + pads_m3,
        pier_formwork_m2,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bearings {
    pub per_support: usize,
    pub count: usize,
    pub expansion_joints: usize,
    pub expansion_joint_length_m: f64,
}

/// Bearings across each support (at least two); one expansion joint at each abutment.
pub fn bearings(inputs: &BridgeInputs, span: &SpanInfo, std: &Std) -> Bearings {
    let per_support = ((inputs.deck_width_m / std.bearing_spacing_m).ceil() as usize).max(2);
    Bearings {
        per_support,
        count: per_support * span.supports,
        expansion_joints: 2,
        expansion_joint_length_m: 2.0 * span.support_length_m,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub name: String,
    pub superstructure_type: SuperType,
    pub foundation: Foundation,
    pub span: SpanInfo,
    pub superstructure: Superstructure,
    pub substructure: Substructure,
    pub bearings: Bearings,
    pub boq: Boq,
    pub warnings: Vec<String>,
    /// Modules run, in order (spec 4.4: dependency-ordered composition).
    pub modules: Vec<&'static str>,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// The steps behind the main derived numbers, with the inputs substituted in (for `--explain`).
fn formulas(
    inputs: &BridgeInputs,
    std: &Std,
    span: &SpanInfo,
    sup: &Superstructure,
    sub: &Substructure,
    brg: &Bearings,
) -> Vec<Formula> {
    let t = std.types[&inputs.superstructure];
    let n_supports = span.supports;
    let mut f = vec![
        Formula::new(
            "total length (m)",
            format!("sum of {} spans = {:.2}", span.spans, span.total_length_m),
        ),
        Formula::new(
            "support line length (m)",
            format!(
                "deck width {:.2} / cos(skew {:.1} deg) = {:.3}",
                inputs.deck_width_m, inputs.skew_deg, span.support_length_m
            ),
        ),
        Formula::new(
            "superstructure depth (m)",
            format!(
                "longest span {:.2} / depth ratio {:.3} = {:.3}",
                span.max_span_m, t.depth_ratio, sup.depth_m
            ),
        ),
        Formula::new(
            "deck area (m2)",
            format!(
                "total length {:.2} x deck width {:.2} = {:.3}",
                span.total_length_m, inputs.deck_width_m, sup.deck_area_m2
            ),
        ),
        Formula::new(
            "superstructure concrete (m3)",
            format!(
                "deck area {:.3} x (depth {:.3} x concrete factor {:.3} + slab {:.3}) = {:.3}",
                sup.deck_area_m2, sup.depth_m, t.concrete_factor, t.deck_slab_thickness_m, sup.concrete_m3
            ),
        ),
        Formula::new(
            "structural steel (t)",
            format!(
                "deck area {:.3} x {:.1} kg/m2 / 1000 = {:.3}",
                sup.deck_area_m2, t.steel_kg_per_m2, sup.steel_t
            ),
        ),
        Formula::new(
            "pier height (m)",
            format!(
                "clearance {:.2} + superstructure depth {:.3} = {:.3}",
                inputs.clearance_m, sup.depth_m, sub.pier_height_m
            ),
        ),
        Formula::new(
            "pier columns (m3)",
            format!(
                "{} piers x {:.1} columns x width {:.2}^2 x height {:.3} = {:.3}",
                sub.piers, std.columns_per_pier, inputs.column_width_m, sub.pier_height_m, sub.columns_m3
            ),
        ),
        Formula::new(
            "pier caps (m3)",
            format!(
                "{} piers x support length {:.3} x cap width {:.2} x cap depth {:.2} = {:.3}",
                sub.piers, span.support_length_m, std.pier_cap_width_m, std.pier_cap_depth_m, sub.caps_m3
            ),
        ),
        Formula::new(
            "abutments (m3)",
            format!(
                "{} abutments x support length {:.3} x height {:.3} x wall {:.2} = {:.3}",
                sub.abutments, span.support_length_m, sub.pier_height_m, std.abutment_wall_thickness_m, sub.abutments_m3
            ),
        ),
        Formula::new(
            "bearings (each)",
            format!(
                "max(2, deck width {:.2} / bearing spacing {:.2} rounded up) = {} per support x {} supports = {}",
                inputs.deck_width_m, std.bearing_spacing_m, brg.per_support, n_supports, brg.count
            ),
        ),
        Formula::new(
            "expansion joints (m)",
            format!("{} joints x support length {:.3} = {:.3}", brg.expansion_joints, span.support_length_m, brg.expansion_joint_length_m),
        ),
    ];
    match inputs.foundation {
        Foundation::Piles => {
            let per_support = sub.piles / n_supports.max(1);
            f.push(Formula::new(
                "piles (each)",
                format!(
                    "{} rows x ceil(support length {:.3} / pile spacing {:.2}) = {} per support x {} supports = {}",
                    std.pile_rows_per_support,
                    span.support_length_m,
                    std.pile_spacing_m,
                    per_support,
                    n_supports,
                    sub.piles
                ),
            ));
            f.push(Formula::new(
                "pile length total (m)",
                format!(
                    "{} piles x pile length {:.2} = {:.2}",
                    sub.piles, inputs.pile_length_m, sub.pile_length_total_m
                ),
            ));
        }
        Foundation::Pads => {
            f.push(Formula::new(
                "pads (m3)",
                format!(
                    "{} supports x (support length {:.3} + 2 x margin {:.2}) x (cap width {:.2} + 2 x margin {:.2}) x thickness {:.2} = {:.3}",
                    n_supports, span.support_length_m, std.pad_margin_m, std.pier_cap_width_m, std.pad_margin_m, std.pad_thickness_m, sub.pads_m3
                ),
            ));
        }
    }
    f.push(Formula::new(
        "reinforcement (t)",
        format!(
            "(superstructure {:.3} + substructure {:.3}) m3 x {:.1} kg/m3 / 1000 = {:.3}",
            sup.concrete_m3,
            sub.concrete_m3,
            std.rebar_kg_per_m3,
            (sup.concrete_m3 + sub.concrete_m3) * std.rebar_kg_per_m3 / 1000.0
        ),
    ));
    f
}

/// Compose the model in dependency order and price it.
pub fn build(inputs: &BridgeInputs, set: &StandardsSet, today: Date) -> Result<Model, BridgeError> {
    let std = Std::from_set(set)?;
    let mut modules = Vec::new();
    let span = span_info(inputs, &std)?;
    modules.push("span");
    let sup = superstructure(inputs, &span, &std);
    modules.push("superstructure");
    let sub = substructure(inputs, &span, &sup, &std);
    modules.push("substructure");
    let brg = bearings(inputs, &span, &std);
    modules.push("bearings");

    let inputs_boq = [
        BoqInput {
            item: "Superstructure concrete".into(),
            quantity: sup.concrete_m3,
            unit: "m3",
            rate_key: "rate_concrete_per_m3",
        },
        BoqInput {
            item: format!("Substructure concrete {}", std.concrete_label),
            quantity: sub.concrete_m3,
            unit: "m3",
            rate_key: "rate_concrete_per_m3",
        },
        BoqInput {
            item: "Reinforcement".into(),
            quantity: (sup.concrete_m3 + sub.concrete_m3) * std.rebar_kg_per_m3 / 1000.0,
            unit: "t",
            rate_key: "rate_reinforcing_per_t",
        },
        BoqInput {
            item: "Structural steel".into(),
            quantity: sup.steel_t,
            unit: "t",
            rate_key: "rate_structural_steel_per_t",
        },
        BoqInput {
            item: "Formwork (soffit and pier faces)".into(),
            quantity: sup.deck_area_m2 + sub.pier_formwork_m2,
            unit: "m2",
            rate_key: "rate_formwork_per_m2",
        },
        BoqInput {
            item: "Piles".into(),
            quantity: sub.pile_length_total_m,
            unit: "m",
            rate_key: "rate_pile_per_m",
        },
        BoqInput {
            item: "Bearings".into(),
            quantity: brg.count as f64,
            unit: "each",
            rate_key: "rate_bearing_each",
        },
        BoqInput {
            item: "Expansion joints".into(),
            quantity: brg.expansion_joint_length_m,
            unit: "m",
            rate_key: "rate_expansion_joint_per_m",
        },
    ];
    let boq = build_boq(&inputs_boq, &std, sup.deck_area_m2, "m2")?;
    modules.push("boq");
    let formulas = formulas(inputs, &std, &span, &sup, &sub, &brg);

    Ok(Model {
        name: inputs.name.clone(),
        superstructure_type: inputs.superstructure,
        foundation: inputs.foundation,
        span,
        superstructure: sup,
        substructure: sub,
        bearings: brg,
        boq,
        warnings: review_warnings(set, today),
        modules,
        formulas,
    })
}

pub fn to_json(m: &Model) -> Value {
    let s = &m.superstructure;
    let b = &m.substructure;
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "bridge": m.name,
        "superstructure": m.superstructure_type.as_str(),
        "foundation": m.foundation.as_str(),
        "modules": m.modules,
        "span": {
            "spans": m.span.spans,
            "total_length_m": m.span.total_length_m,
            "max_span_m": m.span.max_span_m,
            "supports": m.span.supports,
            "interior_piers": m.span.interior_piers,
            "support_length_m": m.span.support_length_m,
        },
        "superstructure_quantities": {
            "depth_m": s.depth_m,
            "deck_area_m2": s.deck_area_m2,
            "concrete_m3": s.concrete_m3,
            "steel_t": s.steel_t,
        },
        "substructure": {
            "pier_height_m": b.pier_height_m,
            "columns_m3": b.columns_m3,
            "caps_m3": b.caps_m3,
            "abutments_m3": b.abutments_m3,
            "piles": b.piles,
            "pile_length_total_m": b.pile_length_total_m,
            "pile_concrete_m3": b.pile_concrete_m3,
            "pads_m3": b.pads_m3,
            "concrete_m3": b.concrete_m3,
            "pier_formwork_m2": b.pier_formwork_m2,
        },
        "bearings": {
            "per_support": m.bearings.per_support,
            "count": m.bearings.count,
            "expansion_joints": m.bearings.expansion_joints,
            "expansion_joint_length_m": m.bearings.expansion_joint_length_m,
        },
        "boq": {
            "lines": m.boq.lines.iter().map(|l| json!({
                "item": l.item, "quantity": l.quantity, "unit": l.unit,
                "rate": l.rate, "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": m.boq.currency_label, "total": m.boq.total,
            "cost_per_m2_deck": m.boq.cost_per_main_unit,
        },
        "warnings": m.warnings,
    })
}

pub fn to_text(m: &Model) -> String {
    let s = &m.superstructure;
    let b = &m.substructure;
    let mut out = format!("BRIDGE: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n", m.name);
    out.push_str(&format!(
        "{} superstructure on {} spans, total {:.1} m, {} supports, skew support length {:.2} m\n",
        m.superstructure_type.as_str(),
        m.span.spans,
        m.span.total_length_m,
        m.span.supports,
        m.span.support_length_m
    ));
    out.push_str(&format!(
        "Depth {:.2} m; deck area {:.1} m2; pier height {:.2} m; foundations {}\n\n",
        s.depth_m,
        s.deck_area_m2,
        b.pier_height_m,
        m.foundation.as_str()
    ));
    out.push_str(&format!("Indicative BOQ ({})\n", m.boq.currency_label));
    out.push_str(&format!("{}\n\n", m.boq));
    out.push_str("Not checked\n");
    for item in NOT_CHECKED {
        out.push_str(&format!("  - {item}\n"));
    }
    if !m.warnings.is_empty() {
        out.push_str("\nWarnings\n");
        for w in &m.warnings {
            out.push_str(&format!("  ! {w}\n"));
        }
    }
    out
}

pub fn boq_csv(m: &Model) -> Result<String, tpt_civil_output::OutputError> {
    let mut rows: Vec<Vec<String>> = m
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
        format!("Total ({})", m.boq.currency_label),
        String::new(),
        String::new(),
        String::new(),
        format!("{:.2}", m.boq.total),
    ]);
    tpt_civil_output::csv_table::csv_table(&["item", "quantity", "unit", "rate", "cost"], &rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> StandardsSet {
        reference_standards().unwrap()
    }

    fn std_() -> Std {
        Std::from_set(&set()).unwrap()
    }

    fn today() -> Date {
        Date::parse("2026-12-23").unwrap()
    }

    fn beam_with(spans: Vec<f64>) -> BridgeInputs {
        BridgeInputs {
            span_lengths_m: spans,
            ..BridgeInputs::reference_three_span_beam()
        }
    }

    #[test]
    fn standards_load_for_every_type() {
        let s = std_();
        assert_eq!(s.types.len(), 6);
        assert_eq!(s.types[&SuperType::Beam].span_max_m, 45.0);
        assert_eq!(s.concrete_label, "N40 (f'c = 40 MPa)");
    }

    #[test]
    fn span_arrangement_hand_calculated() {
        // 30 + 40 + 30 = 100 m; 4 supports; 2 piers; square-on support length 10.5 m.
        let span = span_info(&BridgeInputs::reference_three_span_beam(), &std_()).unwrap();
        assert!((span.total_length_m - 100.0).abs() < 1e-12);
        assert_eq!(span.supports, 4);
        assert_eq!(span.interior_piers, 2);
        assert!((span.support_length_m - 10.5).abs() < 1e-12);
    }

    #[test]
    fn skew_lengthens_the_support_line() {
        // 20 degrees skew on 10 m deck: 10 / cos(20 deg).
        let mut i = BridgeInputs::reference_three_span_beam();
        i.skew_deg = 20.0;
        i.deck_width_m = 10.0;
        let span = span_info(&i, &std_()).unwrap();
        assert!((span.support_length_m - 10.0 / 20.0_f64.to_radians().cos()).abs() < 1e-12);
    }

    #[test]
    fn beam_superstructure_hand_calculated() {
        // Depth = 40 / 18. Concrete = 1050 * (depth * 0.25 + 0.2).
        let i = BridgeInputs::reference_three_span_beam();
        let s = std_();
        let span = span_info(&i, &s).unwrap();
        let sup = superstructure(&i, &span, &s);
        let depth = 40.0 / 18.0;
        assert!((sup.depth_m - depth).abs() < 1e-12);
        assert!((sup.deck_area_m2 - 1050.0).abs() < 1e-9);
        assert!((sup.concrete_m3 - 1050.0 * (depth * 0.25 + 0.2)).abs() < 1e-9);
        assert_eq!(sup.steel_t, 0.0);
    }

    #[test]
    fn substructure_hand_calculated_for_piles() {
        let i = BridgeInputs::reference_three_span_beam();
        let s = std_();
        let span = span_info(&i, &s).unwrap();
        let sup = superstructure(&i, &span, &s);
        let sub = substructure(&i, &span, &sup, &s);
        let h = 5.0 + 40.0 / 18.0;
        assert!((sub.pier_height_m - h).abs() < 1e-12);
        // Columns: 2 piers x 2 columns x 1.2 x 1.2 x height.
        assert!((sub.columns_m3 - 2.0 * 2.0 * 1.44 * h).abs() < 1e-9);
        // Caps: 2 piers x 10.5 x 2.0 x 1.5.
        assert!((sub.caps_m3 - 2.0 * 10.5 * 2.0 * 1.5).abs() < 1e-9);
        // Abutments: 2 x 10.5 x height x 0.6.
        assert!((sub.abutments_m3 - 2.0 * 10.5 * h * 0.6).abs() < 1e-9);
        // Piles: rows 2 x ceil(10.5 / 3) = 8 per support, 4 supports, 12 m each.
        assert_eq!(sub.piles, 32);
        assert!((sub.pile_length_total_m - 384.0).abs() < 1e-9);
        let pile_vol = std::f64::consts::PI * 0.45 * 0.45 * 12.0;
        assert!((sub.pile_concrete_m3 - 32.0 * pile_vol).abs() < 1e-9);
        assert_eq!(sub.pads_m3, 0.0);
    }

    #[test]
    fn pads_replace_piles() {
        let mut i = BridgeInputs::reference_three_span_beam();
        i.foundation = Foundation::Pads;
        let s = std_();
        let span = span_info(&i, &s).unwrap();
        let sup = superstructure(&i, &span, &s);
        let sub = substructure(&i, &span, &sup, &s);
        assert_eq!(sub.piles, 0);
        // Pad per support: (10.5 + 1.0) x (2.0 + 1.0) x 1.5 = 51.75; four supports.
        assert!((sub.pads_m3 - 4.0 * 11.5 * 3.0 * 1.5).abs() < 1e-9);
    }

    #[test]
    fn bearings_hand_calculated() {
        // ceil(10.5 / 2.5) = 5 per support, 4 supports, 2 expansion joints of 10.5 m.
        let b = bearings(
            &BridgeInputs::reference_three_span_beam(),
            &span_info(&BridgeInputs::reference_three_span_beam(), &std_()).unwrap(),
            &std_(),
        );
        assert_eq!(b.per_support, 5);
        assert_eq!(b.count, 20);
        assert!((b.expansion_joint_length_m - 21.0).abs() < 1e-9);
    }

    #[test]
    fn at_least_two_bearings_per_support_on_narrow_decks() {
        let mut i = BridgeInputs::reference_three_span_beam();
        i.deck_width_m = 4.0;
        let b = bearings(&i, &span_info(&i, &std_()).unwrap(), &std_());
        assert_eq!(b.per_support, 2);
    }

    #[test]
    fn boq_total_equals_sum_and_has_eight_lines() {
        let m = build(&BridgeInputs::reference_three_span_beam(), &set(), today()).unwrap();
        assert_eq!(m.boq.lines.len(), 8);
        let sum: f64 = m.boq.lines.iter().map(|l| l.cost).sum();
        assert!((m.boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        assert_eq!(
            m.modules,
            vec!["span", "superstructure", "substructure", "bearings", "boq"]
        );
    }

    #[test]
    fn span_outside_the_type_range_is_rejected_not_clamped() {
        // Beam spans are 15 to 45 m.
        let err = build(&beam_with(vec![30.0, 50.0, 30.0]), &set(), today()).unwrap_err();
        assert!(
            matches!(err, BridgeError::Span(ref m) if m.contains("span 2")),
            "{err}"
        );
        assert!(build(&beam_with(vec![10.0, 30.0]), &set(), today()).is_err());
    }

    #[test]
    fn other_types_use_their_own_ranges() {
        // A 100 m span is inside the box range (30 to 120 m) and outside the beam range (15 to 45 m).
        let mut i = beam_with(vec![100.0]);
        i.superstructure = SuperType::Box;
        assert!(build(&i, &set(), today()).is_ok());
        i.superstructure = SuperType::Beam;
        assert!(build(&i, &set(), today()).is_err());
    }

    #[test]
    fn bad_inputs_are_typed_errors() {
        let mut i = BridgeInputs::reference_three_span_beam();
        i.skew_deg = 50.0;
        assert!(matches!(
            build(&i, &set(), today()),
            Err(BridgeError::Validation(_))
        ));
        let mut j = BridgeInputs::reference_three_span_beam();
        j.span_lengths_m = vec![30.0; 13];
        assert!(matches!(
            build(&j, &set(), today()),
            Err(BridgeError::Span(_))
        ));
        assert!(SuperType::parse("bored").is_err());
        assert!(Foundation::parse("caissons").is_err());
        assert_eq!(SuperType::parse("cable").unwrap(), SuperType::CableStayed);
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&BridgeInputs::reference_three_span_beam(), &set(), today()).unwrap();
        let b = build(&BridgeInputs::reference_three_span_beam(), &set(), today()).unwrap();
        assert_eq!(a, b);
    }
}
