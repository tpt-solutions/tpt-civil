//! Concept-level rural road (spec Phase 2): horizontal alignment, vertical profile, a
//! level-formation section, pavement layers, earthworks from existing ground, drainage
//! allowances, and an indicative BOQ. Concept level only: no pavement design, no
//! sight-distance or superelevation check, no drainage sizing.

pub mod input_file;
use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;
use tpt_civil_linear::{
    earthworks, Alignment, Element, GroundProfile, Point, Pvi, Quantities, SectionTemplate,
    TemplateSchedule, VerticalProfile,
};
pub use tpt_civil_pavement::{Layers, LAYER_RANGE_MM};
use tpt_civil_standards::{review_warnings, Date, Formula, StandardsError, StandardsSet};

/// Standards file, compiled in so the model is deterministic.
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

pub const NOT_CHECKED: [&str; 8] = [
    "Pavement structural design (traffic loading, subgrade CBR, structural number)",
    "Earthworks stability, settlement and compaction control",
    "Sight distance, superelevation and horizontal and vertical design standards",
    "Drainage capacity, pipe sizing and outlet points",
    "Ground model accuracy (the existing ground is taken as level across each section)",
    "Utilities, property access and land requirements",
    "Environmental effects and consents",
    "Traffic management during construction",
];

pub const CAVEAT: &str = "Concept-level road estimate for option comparison and cost planning. \
Not a design. Pavement thicknesses are placeholders, rates are indicative and not a tender price. \
A qualified engineer must check every quantity before use.";

#[derive(Debug, Error)]
pub enum RoadError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Linear(#[from] tpt_civil_linear::LinearError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error("{0}")]
    Inconsistent(String),
}

/// Everything that defines the road. Built once; derivation is pure.
#[derive(Debug, Clone)]
pub struct RoadInputs {
    pub name: String,
    pub alignment: Alignment,
    pub profile: VerticalProfile,
    pub ground: GroundProfile,
    pub templates: TemplateSchedule,
    pub layers: Layers,
    /// Earthworks interval, metres.
    pub interval_m: f64,
}

impl RoadInputs {
    /// Cross-checks the parts: the alignment and the profile must cover the same length,
    /// and the ground must cover the profile.
    pub fn new(
        name: &str,
        alignment: Alignment,
        profile: VerticalProfile,
        ground: GroundProfile,
        templates: TemplateSchedule,
        layers: Layers,
        interval_m: f64,
    ) -> Result<Self, RoadError> {
        check_range("interval_m", interval_m, 1.0, 500.0)?;
        if profile.start_chainage_m() != 0.0 {
            return Err(RoadError::Inconsistent(
                "vertical profile must start at chainage 0".into(),
            ));
        }
        let diff = (alignment.length_m() - profile.end_chainage_m()).abs();
        if diff > 0.5 {
            return Err(RoadError::Inconsistent(format!(
                "alignment length {:.2} m and profile length {:.2} m differ by {:.2} m",
                alignment.length_m(),
                profile.end_chainage_m(),
                diff
            )));
        }
        if ground.start_chainage_m() > 0.0 || ground.end_chainage_m() < profile.end_chainage_m() {
            return Err(RoadError::Inconsistent(
                "existing ground must cover the whole profile".into(),
            ));
        }
        Ok(RoadInputs {
            name: name.to_string(),
            alignment,
            profile,
            ground,
            templates,
            layers,
            interval_m,
        })
    }

    /// Reference road: 2 km rural two-lane road, one horizontal curve, four vertical PVIs,
    /// rolling existing ground. Synthetic data for testing and golden outputs; not a real site.
    pub fn reference_rural_2km() -> Result<Self, RoadError> {
        let alignment = Alignment::new(
            Point { x_m: 0.0, y_m: 0.0 },
            0.0,
            &[
                Element::Tangent { length_m: 700.0 },
                Element::Curve {
                    radius_m: 300.0,
                    deflection_deg: 40.0,
                },
                // 2000 m total: 700 + 300 * 40 deg in radians (209.4395) + 1090.5605.
                Element::Tangent {
                    length_m: 1090.5605,
                },
            ],
        )?;
        let profile = VerticalProfile::new(&[
            Pvi {
                chainage_m: 0.0,
                elevation_m: 50.5,
                curve_length_m: 0.0,
            },
            Pvi {
                chainage_m: 500.0,
                elevation_m: 51.0,
                curve_length_m: 80.0,
            },
            Pvi {
                chainage_m: 1000.0,
                elevation_m: 50.0,
                curve_length_m: 100.0,
            },
            Pvi {
                chainage_m: 1500.0,
                elevation_m: 51.5,
                curve_length_m: 120.0,
            },
            Pvi {
                chainage_m: 2000.0,
                elevation_m: 50.0,
                curve_length_m: 0.0,
            },
        ])?;
        let ground_levels = [
            50.0, 50.8, 51.9, 52.4, 51.7, 50.9, 50.2, 49.1, 48.6, 49.5, 50.6, 51.4, 52.2, 52.0,
            51.1, 50.4, 49.7, 48.8, 48.9, 49.6, 50.5,
        ];
        let points: Vec<(f64, f64)> = ground_levels
            .iter()
            .enumerate()
            .map(|(i, &z)| (i as f64 * 100.0, z))
            .collect();
        let ground = GroundProfile::new(&points)?;
        let templates =
            TemplateSchedule::new(&[(0.0, SectionTemplate::new(2, 3.5, 1.5, 2.0, 2.0)?)])?;
        RoadInputs::new(
            "Reference 2 km rural road (synthetic)",
            alignment,
            profile,
            ground,
            templates,
            Layers::new(100.0, 250.0, 300.0)?,
            20.0,
        )
    }
}

/// Derived quantities. SI units by field suffix.
#[derive(Debug, Clone, PartialEq)]
pub struct RoadDerived {
    pub length_m: f64,
    pub end_easting_m: f64,
    pub end_northing_m: f64,
    pub formation_width_m: f64,
    pub cut_m3: f64,
    pub fill_m3: f64,
    pub pavement_area_m2: f64,
    pub asphalt_m3: f64,
    pub base_m3: f64,
    pub subbase_m3: f64,
    pub table_drain_m: f64,
    pub subsoil_drain_m: f64,
    pub earthworks: Quantities,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// Pure derivation. Pavement width is taken as the formation width (including shoulders),
/// a deliberate simplification noted in the report.
pub fn derive(road: &RoadInputs) -> Result<RoadDerived, RoadError> {
    let length = road.alignment.length_m();
    let end = road.alignment.end_point();
    let t = road.templates.template_at(0.0);
    let formation = t.formation_width_m();
    let earth = earthworks(
        &road.profile,
        &road.ground,
        &road.templates,
        road.interval_m,
    )?;
    let area = formation * length;
    let layer_volume = |mm: f64| area * mm / 1000.0;
    let formulas = vec![
        Formula::new(
            "formation width (m)",
            format!("template width at chainage 0 = {formation:.3}"),
        ),
        Formula::new(
            "pavement area (m2)",
            format!("formation width {formation:.3} x length {length:.2} = {area:.3}"),
        ),
        Formula::new(
            "asphalt (m3)",
            format!(
                "pavement area {area:.3} x asphalt {:.0} mm / 1000 = {:.3}",
                road.layers.asphalt_mm,
                layer_volume(road.layers.asphalt_mm)
            ),
        ),
        Formula::new(
            "base (m3)",
            format!(
                "pavement area {area:.3} x base {:.0} mm / 1000 = {:.3}",
                road.layers.base_mm,
                layer_volume(road.layers.base_mm)
            ),
        ),
        Formula::new(
            "subbase (m3)",
            format!(
                "pavement area {area:.3} x subbase {:.0} mm / 1000 = {:.3}",
                road.layers.subbase_mm,
                layer_volume(road.layers.subbase_mm)
            ),
        ),
        Formula::new(
            "table drains (m)",
            format!("2 sides x length {length:.2} = {:.2}", 2.0 * length),
        ),
        Formula::new(
            "subsoil drains (m)",
            format!("1 run x length {length:.2} = {length:.2}"),
        ),
        Formula::new(
            "cut and fill (m3)",
            format!(
                "average end-area method over {} intervals of {:.1} m: cut {:.3}, fill {:.3}",
                earth.intervals.len(),
                road.interval_m,
                earth.total_cut_m3,
                earth.total_fill_m3
            ),
        ),
    ];
    Ok(RoadDerived {
        length_m: length,
        end_easting_m: end.x_m,
        end_northing_m: end.y_m,
        formation_width_m: formation,
        cut_m3: earth.total_cut_m3,
        fill_m3: earth.total_fill_m3,
        pavement_area_m2: area,
        asphalt_m3: layer_volume(road.layers.asphalt_mm),
        base_m3: layer_volume(road.layers.base_mm),
        subbase_m3: layer_volume(road.layers.subbase_mm),
        table_drain_m: 2.0 * length,
        subsoil_drain_m: length,
        earthworks: earth,
        formulas,
    })
}

struct Rates<'a>(&'a StandardsSet);

impl RateCatalogue for Rates<'_> {
    fn currency_label(&self) -> String {
        self.0.currency_label()
    }
    fn unit_rate(&self, key: &str) -> Option<f64> {
        self.0.value(key).ok()
    }
}

/// Indicative BOQ, priced from the standards set. Main quantity is road length in metres.
pub fn boq(d: &RoadDerived, standards: &StandardsSet) -> Result<Boq, RoadError> {
    let inputs = [
        BoqInput {
            item: "Excavation (cut to waste)".into(),
            quantity: d.cut_m3,
            unit: "m3",
            rate_key: "rate_excavation_per_m3",
        },
        BoqInput {
            item: "Fill (embankment)".into(),
            quantity: d.fill_m3,
            unit: "m3",
            rate_key: "rate_fill_per_m3",
        },
        BoqInput {
            item: "Subbase".into(),
            quantity: d.subbase_m3,
            unit: "m3",
            rate_key: "rate_subbase_per_m3",
        },
        BoqInput {
            item: "Base course".into(),
            quantity: d.base_m3,
            unit: "m3",
            rate_key: "rate_base_per_m3",
        },
        BoqInput {
            item: "Asphalt".into(),
            quantity: d.asphalt_m3,
            unit: "m3",
            rate_key: "rate_asphalt_per_m3",
        },
        BoqInput {
            item: "Table drains (both sides)".into(),
            quantity: d.table_drain_m,
            unit: "m",
            rate_key: "rate_table_drain_per_m",
        },
        BoqInput {
            item: "Subsoil drains".into(),
            quantity: d.subsoil_drain_m,
            unit: "m",
            rate_key: "rate_subsoil_drain_per_m",
        },
    ];
    Ok(build_boq(&inputs, &Rates(standards), d.length_m, "m")?)
}

/// Report data: derived values, BOQ, and rate warnings for a given date.
#[derive(Debug, Clone)]
pub struct RoadReport {
    pub name: String,
    pub standards_name: String,
    pub derived: RoadDerived,
    pub boq: Boq,
    pub warnings: Vec<String>,
    pub layers: Layers,
}

pub fn build_report(
    road: &RoadInputs,
    standards: &StandardsSet,
    today: Date,
) -> Result<RoadReport, RoadError> {
    let derived = derive(road)?;
    let boq = boq(&derived, standards)?;
    Ok(RoadReport {
        name: road.name.clone(),
        standards_name: standards.meta_text("name").unwrap_or("").to_string(),
        derived,
        boq,
        warnings: review_warnings(standards, today),
        layers: road.layers,
    })
}

pub fn to_json(r: &RoadReport) -> Value {
    let d = &r.derived;
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "road": r.name,
        "standards": r.standards_name,
        "inputs": {
            "asphalt_mm": r.layers.asphalt_mm,
            "base_mm": r.layers.base_mm,
            "subbase_mm": r.layers.subbase_mm,
        },
        "derived": {
            "length_m": d.length_m,
            "end_easting_m": d.end_easting_m,
            "end_northing_m": d.end_northing_m,
            "formation_width_m": d.formation_width_m,
            "cut_m3": d.cut_m3,
            "fill_m3": d.fill_m3,
            "pavement_area_m2": d.pavement_area_m2,
            "asphalt_m3": d.asphalt_m3,
            "base_m3": d.base_m3,
            "subbase_m3": d.subbase_m3,
            "table_drain_m": d.table_drain_m,
            "subsoil_drain_m": d.subsoil_drain_m,
        },
        "boq": {
            "lines": r.boq.lines.iter().map(|l| json!({
                "item": l.item, "quantity": l.quantity, "unit": l.unit,
                "rate": l.rate, "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": r.boq.currency_label, "total": r.boq.total,
            "cost_per_m": r.boq.cost_per_main_unit,
        },
        "warnings": r.warnings,
    })
}

pub fn to_text(r: &RoadReport) -> String {
    let d = &r.derived;
    let mut s = String::new();
    s.push_str(&format!(
        "ROAD: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n",
        r.name
    ));
    s.push_str(&format!(
        "Length {:.1} m; formation {:.1} m wide; end at E {:.1}, N {:.1}\n",
        d.length_m, d.formation_width_m, d.end_easting_m, d.end_northing_m
    ));
    s.push_str(&format!(
        "Pavement layers (mm): asphalt {}, base {}, subbase {}\n\n",
        r.layers.asphalt_mm, r.layers.base_mm, r.layers.subbase_mm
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

pub fn boq_csv(r: &RoadReport) -> Result<String, tpt_civil_output::OutputError> {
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

    fn std_() -> StandardsSet {
        reference_standards().unwrap()
    }

    #[test]
    fn reference_road_length_and_end_point() {
        let road = RoadInputs::reference_rural_2km().unwrap();
        let d = derive(&road).unwrap();
        assert!((d.length_m - 2000.0).abs() < 1e-3);
        // The curve is 40 degrees to the left; the end point is not on the x axis.
        assert!(d.end_northing_m > 0.0);
    }

    #[test]
    fn pavement_volumes_hand_calculated() {
        // Formation 2*3.5 + 2*1.5 = 10 m; area 10 * 2000 = 20000 m2 (length is 2000 m to about 1e-5 m).
        // Asphalt 100 mm: 2000 m3; base 250 mm: 5000 m3; subbase 300 mm: 6000 m3.
        let d = derive(&RoadInputs::reference_rural_2km().unwrap()).unwrap();
        assert!((d.formation_width_m - 10.0).abs() < 1e-12);
        assert!((d.pavement_area_m2 - 20_000.0).abs() < 0.01);
        assert!((d.asphalt_m3 - 2000.0).abs() < 0.01);
        assert!((d.base_m3 - 5000.0).abs() < 0.01);
        assert!((d.subbase_m3 - 6000.0).abs() < 0.01);
        assert!((d.table_drain_m - 4000.0).abs() < 0.01);
    }

    #[test]
    fn earthworks_are_both_cut_and_fill_on_rolling_ground() {
        let d = derive(&RoadInputs::reference_rural_2km().unwrap()).unwrap();
        assert!(d.cut_m3 > 0.0 && d.fill_m3 > 0.0);
    }

    #[test]
    fn boq_total_equals_sum_of_lines() {
        let road = RoadInputs::reference_rural_2km().unwrap();
        let r = build_report(&road, &std_(), Date::parse("2026-12-23").unwrap()).unwrap();
        assert_eq!(r.boq.lines.len(), 7);
        let sum: f64 = r.boq.lines.iter().map(|l| l.cost).sum();
        assert!((r.boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        assert!(r.boq.cost_per_main_unit > 0.0);
    }

    #[test]
    fn unreviewed_rates_warn() {
        let road = RoadInputs::reference_rural_2km().unwrap();
        let r = build_report(&road, &std_(), Date::parse("2026-12-23").unwrap()).unwrap();
        assert!(r
            .warnings
            .iter()
            .any(|w| w.starts_with("rate_asphalt_per_m3") && w.contains("not yet reviewed")));
    }

    #[test]
    fn rejects_bad_layers_and_inconsistent_inputs() {
        assert!(Layers::new(10.0, 250.0, 300.0).is_err());
        let road = RoadInputs::reference_rural_2km().unwrap();
        let short = Alignment::new(
            Point { x_m: 0.0, y_m: 0.0 },
            0.0,
            &[Element::Tangent { length_m: 1500.0 }],
        )
        .unwrap();
        assert!(matches!(
            RoadInputs::new(
                "x",
                short,
                road.profile.clone(),
                road.ground.clone(),
                road.templates.clone(),
                road.layers,
                20.0
            ),
            Err(RoadError::Inconsistent(_))
        ));
    }

    #[test]
    fn derivation_is_deterministic() {
        let road = RoadInputs::reference_rural_2km().unwrap();
        assert_eq!(derive(&road).unwrap(), derive(&road).unwrap());
    }
}
