//! Concept-level rural road (spec Phase 2): horizontal alignment, vertical profile, a
//! level-formation section, pavement layers, earthworks from existing ground, drainage
//! allowances, and an indicative BOQ. Concept level only: no pavement design, no
//! sight-distance or superelevation check, no drainage sizing.

use civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use civil_core::validate::check_range;
use civil_core::ValidationError;
use civil_linear::{
    earthworks, Alignment, Element, GroundProfile, Point, Pvi, Quantities, SectionTemplate,
    TemplateSchedule, VerticalProfile,
};
use civil_standards::{stale_warnings, Date, StandardsError, StandardsSet};
use serde_json::{json, Value};
use thiserror::Error;

/// Standards file, compiled in so the model is deterministic.
pub const NZ_ROAD_TOML: &str = include_str!("../data/nz_road.toml");

pub fn nz_road_standards() -> Result<StandardsSet, StandardsError> {
    StandardsSet::from_toml_str(NZ_ROAD_TOML)
}

/// Spec-style ranges for pavement layer thicknesses, in millimetres.
pub const LAYER_RANGE_MM: (f64, f64) = (50.0, 1000.0);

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
    Linear(#[from] civil_linear::LinearError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error("{0}")]
    Inconsistent(String),
}

/// Pavement layer thicknesses, in millimetres, from the top down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layers {
    pub asphalt_mm: f64,
    pub base_mm: f64,
    pub subbase_mm: f64,
}

impl Layers {
    pub fn new(asphalt_mm: f64, base_mm: f64, subbase_mm: f64) -> Result<Self, RoadError> {
        check_range("asphalt_mm", asphalt_mm, LAYER_RANGE_MM.0, LAYER_RANGE_MM.1)?;
        check_range("base_mm", base_mm, LAYER_RANGE_MM.0, LAYER_RANGE_MM.1)?;
        check_range("subbase_mm", subbase_mm, LAYER_RANGE_MM.0, LAYER_RANGE_MM.1)?;
        Ok(Layers {
            asphalt_mm,
            base_mm,
            subbase_mm,
        })
    }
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
    })
}

struct Rates<'a>(&'a StandardsSet);

impl RateCatalogue for Rates<'_> {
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
            rate_key: "rate_excavation_nzd_per_m3",
        },
        BoqInput {
            item: "Fill (embankment)".into(),
            quantity: d.fill_m3,
            unit: "m3",
            rate_key: "rate_fill_nzd_per_m3",
        },
        BoqInput {
            item: "Subbase".into(),
            quantity: d.subbase_m3,
            unit: "m3",
            rate_key: "rate_subbase_nzd_per_m3",
        },
        BoqInput {
            item: "Base course".into(),
            quantity: d.base_m3,
            unit: "m3",
            rate_key: "rate_base_nzd_per_m3",
        },
        BoqInput {
            item: "Asphalt".into(),
            quantity: d.asphalt_m3,
            unit: "m3",
            rate_key: "rate_asphalt_nzd_per_m3",
        },
        BoqInput {
            item: "Table drains (both sides)".into(),
            quantity: d.table_drain_m,
            unit: "m",
            rate_key: "rate_table_drain_nzd_per_m",
        },
        BoqInput {
            item: "Subsoil drains".into(),
            quantity: d.subsoil_drain_m,
            unit: "m",
            rate_key: "rate_subsoil_drain_nzd_per_m",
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
        warnings: stale_warnings(standards, "rate_", today),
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
                "rate_nzd": l.rate, "cost_nzd": l.cost,
            })).collect::<Vec<_>>(),
            "total_nzd": r.boq.total,
            "cost_per_m_nzd": r.boq.cost_per_main_unit,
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
    s.push_str("Indicative BOQ (NZD ex GST)\n");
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

pub fn boq_csv(r: &RoadReport) -> Result<String, civil_output::OutputError> {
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
        "Total (NZD ex GST)".into(),
        String::new(),
        String::new(),
        String::new(),
        format!("{:.2}", r.boq.total),
    ]);
    civil_output::csv_table::csv_table(&["item", "quantity", "unit", "rate_nzd", "cost_nzd"], &rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn std_() -> StandardsSet {
        nz_road_standards().unwrap()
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
        assert!((r.boq.total - civil_boq::round2(sum)).abs() < 1e-9);
        assert!(r.boq.cost_per_main_unit > 0.0);
    }

    #[test]
    fn unreviewed_rates_warn() {
        let road = RoadInputs::reference_rural_2km().unwrap();
        let r = build_report(&road, &std_(), Date::parse("2026-12-23").unwrap()).unwrap();
        assert!(r
            .warnings
            .iter()
            .any(|w| w.starts_with("rate_asphalt_nzd_per_m3") && w.contains("not yet reviewed")));
    }

    #[test]
    fn rejects_bad_layers_and_inconsistent_inputs() {
        assert!(matches!(
            Layers::new(10.0, 250.0, 300.0),
            Err(RoadError::Validation(_))
        ));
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
