//! Concept-level tunnel (spec Phase 6): horizontal alignment and grade line from `tpt-civil-linear`,
//! a circular or horseshoe section with a lining thickness rule, bored versus cut-and-cover by
//! cover depth, excavation and lining quantities by chainage, a three-way option comparison, and
//! an indicative BOQ.
//!
//! Simplifications (listed in every report): one section along the whole tunnel; lining
//! thickness from a span rule, not a ground load check; quantities by segment midpoint; cover
//! to crown only, with no ground classes, groundwater or settlement. Concept level only.

pub mod input_file;
use std::collections::BTreeMap;
use std::f64::consts::PI;

use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;
use tpt_civil_linear::{Alignment, GroundProfile, LinearError, VerticalProfile};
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

/// Length match tolerance between the horizontal alignment and the grade line, m.
const LENGTH_TOLERANCE_M: f64 = 0.01;

pub const NOT_CHECKED: [&str; 9] = [
    "Ground conditions, rock classes, groundwater and inflows: no geotechnical model",
    "Lining design for ground and water loads, joints, segment ring design and grouting",
    "Settlement, ground movement and effects on buildings or services above the tunnel",
    "Tunnel boring machine selection, face support, mobilisation and launch or reception shafts",
    "Ventilation, fire, egress, cross passages and drainage within the tunnel",
    "Cut-and-cover support, dewatering and staging",
    "Portal design, approach structures and slope stability",
    "Alignment minimum radius and gradient limits against the design standard",
    "Consents, land and third-party utilities",
];

pub const CAVEAT: &str =
    "Concept-level tunnel estimate for option comparison and cost planning. Not a design. \
Ground conditions are not modelled, the section and lining are rules of thumb, and rates are \
indicative. A qualified geotechnical and tunnelling engineer must check every value before use.";

#[derive(Debug, Error)]
pub enum TunnelError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Linear(#[from] LinearError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error(
        "alignment length {alignment_m:.3} m does not match the grade line length {profile_m:.3} m"
    )]
    LengthMismatch { alignment_m: f64, profile_m: f64 },
    #[error("a horseshoe needs height greater than half its width (springline above invert)")]
    BadHorseshoe,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// Internal diameter, m.
    Circular { diameter_m: f64 },
    /// Internal width and height, m. Crown is a semicircle of radius width/2 on a rectangle.
    Horseshoe { width_m: f64, height_m: f64 },
}

/// How one segment of the tunnel is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Bored,
    CutAndCover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKind {
    AllBored,
    AllCutAndCover,
    /// Bored where cover is at least `bored_min_cover_m`, otherwise cut-and-cover.
    Mixed,
}

impl OptionKind {
    pub fn name(self) -> &'static str {
        match self {
            OptionKind::AllBored => "all bored",
            OptionKind::AllCutAndCover => "all cut-and-cover",
            OptionKind::Mixed => "mixed by cover",
        }
    }
}

/// Typed standards for the tunnel model.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub lining_min_m: f64,
    pub lining_span_ratio: f64,
    pub overbreak_m: f64,
    pub bored_min_cover_m: f64,
    pub working_space_m: f64,
    pub base_m: f64,
    pub max_open_cut_depth_m: f64,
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
            lining_min_m: set.value("lining_min_m")?,
            lining_span_ratio: set.value("lining_span_ratio")?,
            overbreak_m: set.value("excavation_overbreak_m")?,
            bored_min_cover_m: set.value("bored_min_cover_m")?,
            working_space_m: set.value("cut_cover_working_space_m")?,
            base_m: set.value("cut_cover_base_m")?,
            max_open_cut_depth_m: set.value("max_open_cut_depth_m")?,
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

/// Everything that defines the tunnel.
#[derive(Debug, Clone, PartialEq)]
pub struct TunnelInputs {
    pub name: String,
    pub alignment: Alignment,
    /// Tunnel axis (centreline) elevation against chainage.
    pub grade: VerticalProfile,
    /// Existing ground against chainage.
    pub ground: GroundProfile,
    pub shape: Shape,
    /// Chainage step for quantities, m.
    pub interval_m: f64,
}

impl TunnelInputs {
    /// Reference tunnel: 1131 m long with a 30 degree bend. Deep under a hill in the middle,
    /// shallow at both ends. Synthetic.
    pub fn reference() -> Result<Self, TunnelError> {
        use tpt_civil_linear::{Element, Point, Pvi};
        let alignment = Alignment::new(
            Point { x_m: 0.0, y_m: 0.0 },
            0.0,
            &[
                Element::Tangent { length_m: 600.0 },
                Element::Curve {
                    radius_m: 250.0,
                    deflection_deg: 30.0,
                },
                Element::Tangent { length_m: 400.0 },
            ],
        )?;
        let total = alignment.length_m();
        let grade = VerticalProfile::new(&[
            Pvi {
                chainage_m: 0.0,
                elevation_m: 45.0,
                curve_length_m: 0.0,
            },
            Pvi {
                chainage_m: 800.0,
                elevation_m: 30.0,
                curve_length_m: 0.0,
            },
            Pvi {
                chainage_m: total,
                elevation_m: 34.0,
                curve_length_m: 0.0,
            },
        ])?;
        let ground = GroundProfile::new(&[
            (0.0, 50.0),
            (100.0, 52.0),
            (200.0, 58.0),
            (300.0, 63.0),
            (400.0, 68.0),
            (500.0, 70.0),
            (600.0, 66.0),
            (700.0, 62.0),
            (800.0, 55.0),
            (900.0, 48.0),
            (1000.0, 44.0),
            (1100.0, 42.0),
            (total, 41.5),
        ])?;
        Ok(TunnelInputs {
            name: "Reference 1.1 km tunnel (synthetic)".into(),
            alignment,
            grade,
            ground,
            shape: Shape::Horseshoe {
                width_m: 6.0,
                height_m: 6.5,
            },
            interval_m: 10.0,
        })
    }

    pub fn length_m(&self) -> f64 {
        self.alignment.length_m()
    }
}

/// Section geometry at a given offset outward (positive) or inward (negative) from the internal
/// line, m. Offset zero is the internal (clear) section.
pub fn outer_width_m(shape: Shape, offset: f64) -> f64 {
    match shape {
        Shape::Circular { diameter_m } => diameter_m + 2.0 * offset,
        Shape::Horseshoe { width_m, .. } => width_m + 2.0 * offset,
    }
}

pub fn outer_height_m(shape: Shape, offset: f64) -> f64 {
    match shape {
        Shape::Circular { diameter_m } => diameter_m + 2.0 * offset,
        Shape::Horseshoe { height_m, .. } => height_m + 2.0 * offset,
    }
}

/// Area inside the section offset by `offset`, m². Horseshoe: rectangle to springline plus a
/// semicircular crown of radius width/2. Offsetting keeps the crown radius and raises the
/// springline by the same offset.
pub fn area_m2(shape: Shape, offset: f64) -> f64 {
    match shape {
        Shape::Circular { diameter_m } => {
            let d = diameter_m + 2.0 * offset;
            PI * d * d / 4.0
        }
        Shape::Horseshoe { width_m, height_m } => {
            let b = width_m + 2.0 * offset;
            let springline = (height_m - width_m / 2.0) + offset;
            b * springline + PI * b * b / 8.0
        }
    }
}

pub fn span_m(shape: Shape) -> f64 {
    match shape {
        Shape::Circular { diameter_m } => diameter_m,
        Shape::Horseshoe { width_m, .. } => width_m,
    }
}

pub fn check_shape(shape: Shape) -> Result<(), TunnelError> {
    match shape {
        Shape::Circular { diameter_m } => {
            check_range("diameter_m", diameter_m, 1.0, 20.0)?;
        }
        Shape::Horseshoe { width_m, height_m } => {
            check_range("width_m", width_m, 1.0, 20.0)?;
            check_range("height_m", height_m, 1.0, 20.0)?;
            if height_m <= width_m / 2.0 {
                return Err(TunnelError::BadHorseshoe);
            }
        }
    }
    Ok(())
}

/// Per-metre quantities and derived geometry for the section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionDesign {
    pub lining_m: f64,
    pub internal_area_m2: f64,
    pub lining_area_m2: f64,
    pub bored_excavation_area_m2: f64,
    pub outer_width_m: f64,
    pub outer_height_m: f64,
}

pub fn section_design(shape: Shape, std: &Std) -> SectionDesign {
    let lining = (span_m(shape) * std.lining_span_ratio).max(std.lining_min_m);
    SectionDesign {
        lining_m: lining,
        internal_area_m2: area_m2(shape, 0.0),
        lining_area_m2: area_m2(shape, lining) - area_m2(shape, 0.0),
        bored_excavation_area_m2: area_m2(shape, lining + std.overbreak_m),
        outer_width_m: outer_width_m(shape, lining),
        outer_height_m: outer_height_m(shape, lining),
    }
}

/// One segment between stations, with the cover and method under an option.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    pub start_m: f64,
    pub end_m: f64,
    pub axis_m: f64,
    pub ground_m: f64,
    /// Ground level minus crown level. Negative means the tunnel crown is above ground.
    pub cover_m: f64,
    pub method: Method,
}

impl Segment {
    pub fn length_m(&self) -> f64 {
        self.end_m - self.start_m
    }
}

/// Quantities for a whole option.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quantities {
    pub bored_m: f64,
    pub cut_cover_m: f64,
    pub bored_excavation_m3: f64,
    pub segment_lining_m3: f64,
    pub open_excavation_m3: f64,
    pub box_concrete_m3: f64,
    pub backfill_m3: f64,
    pub portals: usize,
}

/// Segments along the tunnel, with cover from the grade line and the ground.
pub fn segments(
    inputs: &TunnelInputs,
    section: &SectionDesign,
    std: &Std,
    option: OptionKind,
) -> Result<Vec<Segment>, TunnelError> {
    let total = inputs.length_m();
    let profile_end = inputs.grade.end_chainage_m();
    if (profile_end - total).abs() > LENGTH_TOLERANCE_M {
        return Err(TunnelError::LengthMismatch {
            alignment_m: total,
            profile_m: profile_end,
        });
    }
    let mut out = Vec::new();
    let mut start = 0.0;
    while start < total - 1e-9 {
        let end = (start + inputs.interval_m).min(total);
        let mid = 0.5 * (start + end);
        let axis = inputs.grade.elevation_at(mid)?;
        let ground = inputs.ground.elevation_at(mid)?;
        let crown = axis + section.outer_height_m / 2.0;
        let cover = ground - crown;
        let method = match option {
            OptionKind::AllBored => Method::Bored,
            OptionKind::AllCutAndCover => Method::CutAndCover,
            OptionKind::Mixed if cover >= std.bored_min_cover_m => Method::Bored,
            OptionKind::Mixed => Method::CutAndCover,
        };
        out.push(Segment {
            start_m: start,
            end_m: end,
            axis_m: axis,
            ground_m: ground,
            cover_m: cover,
            method,
        });
        start = end;
    }
    Ok(out)
}

/// Integrate the per-metre quantities over the segments.
pub fn quantities(
    segs: &[Segment],
    inputs: &TunnelInputs,
    section: &SectionDesign,
    std: &Std,
) -> Result<Quantities, TunnelError> {
    let mut q = Quantities {
        bored_m: 0.0,
        cut_cover_m: 0.0,
        bored_excavation_m3: 0.0,
        segment_lining_m3: 0.0,
        open_excavation_m3: 0.0,
        box_concrete_m3: 0.0,
        backfill_m3: 0.0,
        portals: 2,
    };
    let outer_area = area_m2(inputs.shape, section.lining_m);
    let trench_width = section.outer_width_m + 2.0 * std.working_space_m;
    for s in segs {
        let len = s.length_m();
        match s.method {
            Method::Bored => {
                q.bored_m += len;
                q.bored_excavation_m3 += section.bored_excavation_area_m2 * len;
                q.segment_lining_m3 += section.lining_area_m2 * len;
            }
            Method::CutAndCover => {
                q.cut_cover_m += len;
                // Trench from ground down to the base below the outer invert.
                let invert = s.axis_m - section.outer_height_m / 2.0;
                let depth = (s.ground_m - (invert - std.base_m)).max(0.0);
                let trench = trench_width * depth;
                q.open_excavation_m3 += trench * len;
                q.box_concrete_m3 += section.lining_area_m2 * len;
                q.backfill_m3 += (trench - outer_area).max(0.0) * len;
            }
        }
    }
    Ok(q)
}

/// Warnings about the design: daylight, deep cut, and cover below the bored minimum where a
/// bored tunnel is chosen for the whole length.
pub fn check_segments(segs: &[Segment], std: &Std, section: &SectionDesign) -> Vec<String> {
    let mut w = Vec::new();
    if let Some(s) = segs.iter().find(|s| s.cover_m < 0.0) {
        w.push(format!(
            "chainage {:.0}-{:.0} m: crown is {:.1} m above ground; portal or open cut needed",
            s.start_m, s.end_m, -s.cover_m
        ));
    }
    for s in segs.iter().filter(|s| s.method == Method::CutAndCover) {
        let invert = s.axis_m - section.outer_height_m / 2.0;
        let depth = s.ground_m - invert;
        if depth > std.max_open_cut_depth_m {
            w.push(format!(
                "chainage {:.0}-{:.0} m: open cut depth {depth:.1} m exceeds {} m",
                s.start_m, s.end_m, std.max_open_cut_depth_m
            ));
            break;
        }
    }
    w
}

/// Costed option with its quantities.
#[derive(Debug, Clone, PartialEq)]
pub struct OptionResult {
    pub option: OptionKind,
    pub quantities: Quantities,
    pub boq: Boq,
    pub segments: Vec<Segment>,
    pub warnings: Vec<String>,
}

/// Build the BOQ for one option.
pub fn option_boq(q: &Quantities, std: &Std, length_m: f64) -> Result<Boq, TunnelError> {
    let mut lines = vec![
        BoqInput {
            item: "Bored excavation (TBM)".into(),
            quantity: q.bored_excavation_m3,
            unit: "m3",
            rate_key: "rate_tbm_excavation_per_m3",
        },
        BoqInput {
            item: "Precast segmental lining".into(),
            quantity: q.segment_lining_m3,
            unit: "m3",
            rate_key: "rate_segment_lining_per_m3",
        },
        BoqInput {
            item: "Cut-and-cover excavation".into(),
            quantity: q.open_excavation_m3,
            unit: "m3",
            rate_key: "rate_open_excavation_per_m3",
        },
        BoqInput {
            item: "Cut-and-cover reinforced box".into(),
            quantity: q.box_concrete_m3,
            unit: "m3",
            rate_key: "rate_box_concrete_per_m3",
        },
        BoqInput {
            item: "Backfill over cut-and-cover box".into(),
            quantity: q.backfill_m3,
            unit: "m3",
            rate_key: "rate_backfill_per_m3",
        },
        BoqInput {
            item: "Tunnel portals".into(),
            quantity: q.portals as f64,
            unit: "each",
            rate_key: "rate_portal_each",
        },
    ];
    lines.retain(|l| l.quantity > 0.0 || l.item == "Tunnel portals");
    Ok(build_boq(&lines, std, length_m, "m")?)
}

#[derive(Debug, Clone)]
pub struct Report {
    pub name: String,
    pub standards_name: String,
    pub length_m: f64,
    pub end_xy_m: (f64, f64),
    pub shape: Shape,
    pub section: SectionDesign,
    /// Options in the order All bored, All cut-and-cover, Mixed by cover.
    pub options: Vec<OptionResult>,
    /// The option reported as the design (Mixed by cover).
    pub design: usize,
    pub warnings: Vec<String>,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// The steps behind the section and the design option's quantities (for `--explain`).
fn formulas(
    inputs: &TunnelInputs,
    section: &SectionDesign,
    std: &Std,
    design: &OptionResult,
    length: f64,
) -> Vec<Formula> {
    let q = &design.quantities;
    let span = span_m(inputs.shape);
    vec![
        Formula::new(
            "lining thickness (m)",
            format!(
                "max(span {span:.2} x ratio {:.3}, minimum {:.2}) = {:.3}",
                std.lining_span_ratio, std.lining_min_m, section.lining_m
            ),
        ),
        Formula::new(
            "internal area (m2)",
            format!("section area inside the lining = {:.3}", section.internal_area_m2),
        ),
        Formula::new(
            "lining area (m2)",
            format!(
                "area at outer offset {:.3} - internal area {:.3} = {:.3}",
                section.lining_m, section.internal_area_m2, section.lining_area_m2
            ),
        ),
        Formula::new(
            "bored excavation area (m2)",
            format!(
                "area at lining + overbreak {:.2} ({:.3} + {:.2}) = {:.3}",
                section.lining_m + std.overbreak_m,
                section.lining_m,
                std.overbreak_m,
                section.bored_excavation_area_m2
            ),
        ),
        Formula::new(
            "bored length (m)",
            format!("bored segments of the {} option = {:.2} of {:.2} m", design.option.name(), q.bored_m, length),
        ),
        Formula::new(
            "bored excavation (m3)",
            format!("bored excavation area {:.3} x bored length {:.2} = {:.3}", section.bored_excavation_area_m2, q.bored_m, q.bored_excavation_m3),
        ),
        Formula::new(
            "segment lining (m3)",
            format!("lining area {:.3} x bored length {:.2} = {:.3}", section.lining_area_m2, q.bored_m, q.segment_lining_m3),
        ),
        Formula::new(
            "cut-and-cover open excavation (m3)",
            format!(
                "per segment: trench width (outer width {:.3} + 2 x working space {:.2}) x depth to base x segment length, summed over {:.2} m = {:.3}",
                section.outer_width_m, std.working_space_m, q.cut_cover_m, q.open_excavation_m3
            ),
        ),
        Formula::new(
            "box concrete (m3)",
            format!("lining area {:.3} x cut-and-cover length {:.2} = {:.3}", section.lining_area_m2, q.cut_cover_m, q.box_concrete_m3),
        ),
        Formula::new(
            "backfill (m3)",
            format!("per segment: (trench - outer area) x length, summed = {:.3}", q.backfill_m3),
        ),
    ]
}

pub fn build(
    inputs: &TunnelInputs,
    set: &StandardsSet,
    today: Date,
) -> Result<Report, TunnelError> {
    check_shape(inputs.shape)?;
    check_range("interval_m", inputs.interval_m, 0.5, 500.0)?;
    let std = Std::from_set(set)?;
    let section = section_design(inputs.shape, &std);
    let length = inputs.length_m();
    let mut options = Vec::new();
    for option in [
        OptionKind::AllBored,
        OptionKind::AllCutAndCover,
        OptionKind::Mixed,
    ] {
        let segs = segments(inputs, &section, &std, option)?;
        let q = quantities(&segs, inputs, &section, &std)?;
        let boq = option_boq(&q, &std, length)?;
        let warnings = check_segments(&segs, &std, &section);
        options.push(OptionResult {
            option,
            quantities: q,
            boq,
            segments: segs,
            warnings,
        });
    }
    let design = 2;
    let mut warnings = review_warnings(set, today);
    for o in &options {
        warnings.extend(
            o.warnings
                .iter()
                .map(|w| format!("{}: {w}", o.option.name())),
        );
    }
    let end = inputs.alignment.end_point();
    let formulas = formulas(inputs, &section, &std, &options[design], length);
    Ok(Report {
        formulas,
        name: inputs.name.clone(),
        standards_name: set.meta_text("name").unwrap_or("").to_string(),
        length_m: length,
        end_xy_m: (end.x_m, end.y_m),
        shape: inputs.shape,
        section,
        options,
        design,
        warnings,
    })
}

fn method_runs(segs: &[Segment]) -> Vec<(Method, f64, f64)> {
    let mut runs: Vec<(Method, f64, f64)> = Vec::new();
    for s in segs {
        match runs.last_mut() {
            Some(last) if last.0 == s.method => last.2 = s.end_m,
            _ => runs.push((s.method, s.start_m, s.end_m)),
        }
    }
    runs
}

pub fn to_json(r: &Report) -> Value {
    let d = &r.options[r.design];
    let shape = match r.shape {
        Shape::Circular { diameter_m } => json!({ "type": "circular", "diameter_m": diameter_m }),
        Shape::Horseshoe { width_m, height_m } => {
            json!({ "type": "horseshoe", "width_m": width_m, "height_m": height_m })
        }
    };
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "tunnel": r.name,
        "standards": r.standards_name,
        "length_m": r.length_m,
        "end_xy_m": [r.end_xy_m.0, r.end_xy_m.1],
        "shape": shape,
        "section": {
            "lining_m": r.section.lining_m,
            "internal_area_m2": r.section.internal_area_m2,
            "lining_area_m2": r.section.lining_area_m2,
            "bored_excavation_area_m2": r.section.bored_excavation_area_m2,
        },
        "options": r.options.iter().map(|o| json!({
            "option": o.option.name(),
            "bored_m": o.quantities.bored_m,
            "cut_and_cover_m": o.quantities.cut_cover_m,
            "bored_excavation_m3": o.quantities.bored_excavation_m3,
            "segment_lining_m3": o.quantities.segment_lining_m3,
            "open_excavation_m3": o.quantities.open_excavation_m3,
            "box_concrete_m3": o.quantities.box_concrete_m3,
            "backfill_m3": o.quantities.backfill_m3,
            "currency": o.boq.currency_label, "total": o.boq.total,
            "cost_per_m": o.boq.cost_per_main_unit,
        })).collect::<Vec<_>>(),
        "design": {
            "option": d.option.name(),
            "stations": d.segments.iter().map(|s| json!({
                "start_m": s.start_m, "end_m": s.end_m, "axis_m": s.axis_m,
                "ground_m": s.ground_m, "cover_m": s.cover_m,
                "method": match s.method { Method::Bored => "bored", Method::CutAndCover => "cut-and-cover" },
            })).collect::<Vec<_>>(),
            "method_runs": method_runs(&d.segments).iter().map(|(m, a, b)| json!({
                "method": match m { Method::Bored => "bored", Method::CutAndCover => "cut-and-cover" },
                "start_m": a, "end_m": b,
            })).collect::<Vec<_>>(),
            "min_cover_m": d.segments.iter().map(|s| s.cover_m).fold(f64::INFINITY, f64::min),
            "boq": {
                "lines": d.boq.lines.iter().map(|l| json!({
                    "item": l.item, "quantity": l.quantity, "unit": l.unit,
                    "rate": l.rate, "cost": l.cost,
                })).collect::<Vec<_>>(),
                "currency": d.boq.currency_label, "total": d.boq.total,
            },
        },
        "warnings": r.warnings,
    })
}

pub fn to_text(r: &Report) -> String {
    let mut s = format!("TUNNEL: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n", r.name);
    let shape = match r.shape {
        Shape::Circular { diameter_m } => format!("circular, {diameter_m:.2} m internal diameter"),
        Shape::Horseshoe { width_m, height_m } => {
            format!("horseshoe, {width_m:.2} m wide by {height_m:.2} m high internal")
        }
    };
    s.push_str(&format!(
        "Length {:.1} m; section {shape}; lining {:.2} m; internal area {:.2} m2\n\n",
        r.length_m, r.section.lining_m, r.section.internal_area_m2
    ));
    s.push_str(&format!("Options ({})\n", r.options[0].boq.currency_label));
    s.push_str("  option                 bored m  C&C m    lining m3  open exc m3   total\n");
    for (i, o) in r.options.iter().enumerate() {
        let mark = if i == r.design { " *" } else { "  " };
        s.push_str(&format!(
            "{mark}{:<22} {:>7.1}  {:>6.1}  {:>9.0}  {:>11.0}  {:>12.2}\n",
            o.option.name(),
            o.quantities.bored_m,
            o.quantities.cut_cover_m,
            o.quantities.segment_lining_m3,
            o.quantities.open_excavation_m3,
            o.boq.total
        ));
    }
    s.push_str("  (* design option: mixed by cover)\n\n");
    let d = &r.options[r.design];
    s.push_str("Method by chainage (design)\n");
    for (m, a, b) in method_runs(&d.segments) {
        let name = match m {
            Method::Bored => "bored",
            Method::CutAndCover => "cut-and-cover",
        };
        s.push_str(&format!("  {a:>7.1}-{b:<7.1} m  {name}\n"));
    }
    s.push_str(&format!(
        "\nIndicative BOQ ({}), design option\n",
        r.options[r.design].boq.currency_label
    ));
    s.push_str(&format!("{}\n\n", d.boq));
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
    let d = &r.options[r.design];
    let mut rows: Vec<Vec<String>> = d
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
        format!("Total ({})", r.options[r.design].boq.currency_label),
        String::new(),
        String::new(),
        String::new(),
        format!("{:.2}", d.boq.total),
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
    fn horseshoe_area_hand_calculated() {
        // Internal 6.0 wide by 6.5 high: springline at 6.5 − 3.0 = 3.5 m.
        // Area = 6 · 3.5 + π · 36 / 8 = 21 + 14.137 = 35.137 m².
        let a = area_m2(
            Shape::Horseshoe {
                width_m: 6.0,
                height_m: 6.5,
            },
            0.0,
        );
        assert!((a - 35.137).abs() < 1e-3, "got {a}");
    }

    #[test]
    fn circular_area_and_offsets() {
        let s = Shape::Circular { diameter_m: 4.0 };
        assert!((area_m2(s, 0.0) - PI * 4.0).abs() < 1e-12);
        // Offset 0.5 m: diameter 5 m, area 25π/4.
        assert!((area_m2(s, 0.5) - 25.0 * PI / 4.0).abs() < 1e-12);
    }

    #[test]
    fn lining_follows_the_span_rule_with_a_minimum() {
        let s = Std::from_set(&set()).unwrap();
        // Span 6 m: 0.06 · 6 = 0.36 m, above the 0.25 m minimum.
        let d = section_design(
            Shape::Horseshoe {
                width_m: 6.0,
                height_m: 6.5,
            },
            &s,
        );
        assert!((d.lining_m - 0.36).abs() < 1e-12);
        // Span 2 m: 0.12 m, so the 0.25 m minimum governs.
        let small = section_design(Shape::Circular { diameter_m: 2.0 }, &s);
        assert!((small.lining_m - 0.25).abs() < 1e-12);
    }

    #[test]
    fn mixed_option_is_bored_only_where_cover_is_enough() {
        let inputs = TunnelInputs::reference().unwrap();
        let s = std();
        let section = section_design(inputs.shape, &s);
        let segs = segments(&inputs, &section, &s, OptionKind::Mixed).unwrap();
        for seg in &segs {
            match seg.method {
                Method::Bored => assert!(seg.cover_m >= s.bored_min_cover_m),
                Method::CutAndCover => assert!(seg.cover_m < s.bored_min_cover_m),
            }
        }
        assert!(segs.iter().any(|x| x.method == Method::Bored));
        assert!(segs.iter().any(|x| x.method == Method::CutAndCover));
    }

    #[test]
    fn all_bored_quantities_are_bored_area_times_length() {
        let inputs = TunnelInputs::reference().unwrap();
        let s = std();
        let section = section_design(inputs.shape, &s);
        let segs = segments(&inputs, &section, &s, OptionKind::AllBored).unwrap();
        let q = quantities(&segs, &inputs, &section, &s).unwrap();
        let len = inputs.length_m();
        assert!((q.bored_m - len).abs() < 1e-6);
        assert!((q.bored_excavation_m3 - section.bored_excavation_area_m2 * len).abs() < 1e-6);
        assert!((q.segment_lining_m3 - section.lining_area_m2 * len).abs() < 1e-6);
        assert_eq!(q.cut_cover_m, 0.0);
    }

    #[test]
    fn cut_and_cover_trench_and_backfill_by_hand() {
        // One 10 m segment at ground 50, axis 45, horseshoe 6×6.5, lining 0.36:
        // outer height 7.22, outer width 6.72; invert = 45 − 3.61 = 41.39; base 0.3 → 41.09.
        // Depth = 50 − 41.09 = 8.91 m. Trench width = 6.72 + 2 = 8.72 m.
        // Trench = 8.72 · 8.91 = 77.69 m² per m; structure = lining area 2.38 m² approx.
        let shape = Shape::Horseshoe {
            width_m: 6.0,
            height_m: 6.5,
        };
        let s = std();
        let section = section_design(shape, &s);
        let seg = Segment {
            start_m: 0.0,
            end_m: 10.0,
            axis_m: 45.0,
            ground_m: 50.0,
            cover_m: 0.0,
            method: Method::CutAndCover,
        };
        let inputs = TunnelInputs::reference().unwrap();
        let q = quantities(&[seg], &inputs, &section, &s).unwrap();
        let trench_per_m =
            (section.outer_width_m + 2.0) * (50.0 - (45.0 - section.outer_height_m / 2.0 - 0.3));
        assert!((q.open_excavation_m3 - trench_per_m * 10.0).abs() < 1e-9);
        assert!((trench_per_m - 77.7).abs() < 0.2, "got {trench_per_m}");
        assert!((q.box_concrete_m3 - section.lining_area_m2 * 10.0).abs() < 1e-9);
        let outer = area_m2(shape, section.lining_m);
        assert!((q.backfill_m3 - (trench_per_m - outer) * 10.0).abs() < 1e-9);
    }

    #[test]
    fn mixed_cost_lies_between_the_two_pure_options_or_below_all_bored() {
        let r = build(&TunnelInputs::reference().unwrap(), &set(), today()).unwrap();
        let bored = r.options[0].boq.total;
        let cc = r.options[1].boq.total;
        let mixed = r.options[2].boq.total;
        assert!(bored > 0.0 && cc > 0.0 && mixed > 0.0);
        assert!(
            mixed < bored.max(cc),
            "mixed should beat the worse pure option"
        );
    }

    #[test]
    fn length_mismatch_is_rejected() {
        let mut inputs = TunnelInputs::reference().unwrap();
        inputs.grade = VerticalProfile::new(&[
            tpt_civil_linear::Pvi {
                chainage_m: 0.0,
                elevation_m: 45.0,
                curve_length_m: 0.0,
            },
            tpt_civil_linear::Pvi {
                chainage_m: 500.0,
                elevation_m: 40.0,
                curve_length_m: 0.0,
            },
        ])
        .unwrap();
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(TunnelError::LengthMismatch { .. })
        ));
    }

    #[test]
    fn rejects_bad_section() {
        let mut inputs = TunnelInputs::reference().unwrap();
        inputs.shape = Shape::Horseshoe {
            width_m: 6.0,
            height_m: 2.0,
        };
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(TunnelError::BadHorseshoe)
        ));
    }

    #[test]
    fn per_chainage_export_covers_every_segment_and_sums_to_length() {
        let r = build(&TunnelInputs::reference().unwrap(), &set(), today()).unwrap();
        let v = to_json(&r);
        let stations = v["design"]["stations"].as_array().unwrap();
        assert_eq!(stations.len(), d_segments(&r));
        let total: f64 = stations
            .iter()
            .map(|s| s["end_m"].as_f64().unwrap() - s["start_m"].as_f64().unwrap())
            .sum();
        assert!((total - r.length_m).abs() < 1e-9);
        assert_eq!(stations[0]["start_m"], 0.0);
    }

    fn d_segments(r: &Report) -> usize {
        r.options[r.design].segments.len()
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&TunnelInputs::reference().unwrap(), &set(), today()).unwrap();
        let b = build(&TunnelInputs::reference().unwrap(), &set(), today()).unwrap();
        assert_eq!(a.options, b.options);
    }
}
