//! Concept-level airfield pavement (spec Phase 7): runway and taxiway rectangles, a pavement
//! layer set chosen by aircraft class from a design-rule table, layer volumes from the shared
//! `tpt-civil-pavement` crate, subgrade area, and an indicative BOQ.
//!
//! The class table is a placeholder, not a design. Each surface also has a subgrade CBR and
//! annual aircraft movements, which scale the class thicknesses by a placeholder rule (see
//! `design_factor`). No aircraft loading or design method is applied. Concept level only.

pub mod input_file;
use std::collections::BTreeMap;

use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;
use tpt_civil_pavement::Layers;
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

/// Aircraft classes in the standards file, lightest first.
pub const CLASSES: [&str; 3] = ["light", "medium", "heavy"];

pub const NOT_CHECKED: [&str; 9] = [
    "Subgrade CBR scales the thickness by a placeholder rule: no field test, modulus or drainage",
    "Traffic scales the thickness by a placeholder rule: no aircraft loading, pass count or design life",
    "Thickness is a placeholder class table with a placeholder CBR and traffic rule, not a cited design procedure",
    "Runway strip, shoulders, blast protection and taxiway shoulders",
    "Grading, drainage, ground lighting, markings and navaids",
    "Joint layout, surface friction, rubber removal and pavement condition",
    "Aerodrome certification and obstacle limitation surfaces",
    "Rates are placeholders and are not a tender price",
    "Consents and land requirements",
];

pub const CAVEAT: &str =
    "Concept-level airfield pavement estimate for option comparison and cost planning. Not a \
design. The layer thicknesses are placeholders by aircraft class, subgrade strength is not \
modelled, and rates are indicative. An airfield pavement engineer must design and check the \
pavement before use.";

/// Subgrade CBR used when a surface gives none. Equal to the profile's `ref_cbr_percent`.
pub const DEFAULT_CBR_PERCENT: f64 = 5.0;
/// Annual movements used when a surface gives none. Equal to the profile's `ref_annual_movements`.
pub const DEFAULT_ANNUAL_MOVEMENTS: f64 = 5_000.0;

#[derive(Debug, Error)]
pub enum AirfieldError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
    #[error(
        "surface '{surface}' uses aircraft class '{class}', which the design rules do not define"
    )]
    UnknownClass { surface: String, class: String },
}

/// Typed design-rule table and rates.
#[derive(Debug, Clone, PartialEq)]
pub struct Std {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    pub classes: BTreeMap<String, Layers>,
    pub rates: BTreeMap<String, f64>,
    /// Placeholder CBR and traffic rule: the CBR and movements at which the class table applies.
    pub ref_cbr_percent: f64,
    pub cbr_exponent: f64,
    pub ref_annual_movements: f64,
    pub movement_exponent: f64,
}

/// Placeholder scaling of the class thicknesses:
/// (ref CBR / CBR)^cbr_exponent x (movements / ref movements)^movement_exponent.
/// Weaker subgrade and more traffic both give a factor above one. It is not a design method.
pub fn design_factor(cbr_percent: f64, annual_movements: f64, std: &Std) -> f64 {
    (std.ref_cbr_percent / cbr_percent).powf(std.cbr_exponent)
        * (annual_movements / std.ref_annual_movements).powf(std.movement_exponent)
}

impl Std {
    pub fn from_set(set: &StandardsSet) -> Result<Self, AirfieldError> {
        let mut classes = BTreeMap::new();
        for c in CLASSES {
            let layers = Layers::new(
                set.value(&format!("{c}_asphalt_mm"))?,
                set.value(&format!("{c}_base_mm"))?,
                set.value(&format!("{c}_subbase_mm"))?,
            )?;
            classes.insert(c.to_string(), layers);
        }
        let rates = set
            .values
            .keys()
            .filter(|k| k.starts_with("rate_"))
            .map(|k| Ok((k.clone(), set.value(k)?)))
            .collect::<Result<_, StandardsError>>()?;
        Ok(Std {
            currency_label: set.currency_label(),
            classes,
            rates,
            ref_cbr_percent: set.value("ref_cbr_percent")?,
            cbr_exponent: set.value("cbr_exponent")?,
            ref_annual_movements: set.value("ref_annual_movements")?,
            movement_exponent: set.value("movement_exponent")?,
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

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Surface {
    pub name: String,
    pub length_m: f64,
    pub width_m: f64,
    pub class: String,
    /// Subgrade CBR, %. Input to the placeholder scaling rule only.
    #[serde(default = "default_cbr")]
    pub cbr_percent: f64,
    /// Design aircraft movements per year. Input to the placeholder scaling rule only.
    #[serde(default = "default_movements")]
    pub annual_movements: f64,
}

fn default_cbr() -> f64 {
    DEFAULT_CBR_PERCENT
}

fn default_movements() -> f64 {
    DEFAULT_ANNUAL_MOVEMENTS
}

#[derive(Debug, Clone, PartialEq)]
pub struct AirfieldInputs {
    pub name: String,
    pub surfaces: Vec<Surface>,
}

impl AirfieldInputs {
    /// Reference airfield: a 1800 m by 30 m runway for medium aircraft and a 1200 m by 15 m
    /// taxiway for light aircraft. Synthetic.
    pub fn reference() -> Self {
        AirfieldInputs {
            name: "Reference airfield pavement (synthetic)".into(),
            surfaces: vec![
                Surface {
                    name: "Runway".into(),
                    length_m: 1800.0,
                    width_m: 30.0,
                    class: "medium".into(),
                    cbr_percent: DEFAULT_CBR_PERCENT,
                    annual_movements: DEFAULT_ANNUAL_MOVEMENTS,
                },
                Surface {
                    name: "Taxiway".into(),
                    length_m: 1200.0,
                    width_m: 15.0,
                    class: "light".into(),
                    cbr_percent: DEFAULT_CBR_PERCENT,
                    annual_movements: DEFAULT_ANNUAL_MOVEMENTS,
                },
            ],
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceDesign {
    pub name: String,
    pub class: String,
    pub cbr_percent: f64,
    pub annual_movements: f64,
    /// Placeholder CBR and traffic factor applied to the class thicknesses (1.0 at the reference).
    pub design_factor: f64,
    pub area_m2: f64,
    pub layers: Layers,
    pub asphalt_m3: f64,
    pub base_m3: f64,
    pub subbase_m3: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Design {
    pub surfaces: Vec<SurfaceDesign>,
    pub total_area_m2: f64,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

pub fn design(inputs: &AirfieldInputs, std: &Std) -> Result<Design, AirfieldError> {
    let mut surfaces = Vec::with_capacity(inputs.surfaces.len());
    let mut formulas = Vec::new();
    for s in &inputs.surfaces {
        check_range("length_m", s.length_m, 10.0, 10_000.0)?;
        check_range("width_m", s.width_m, 5.0, 500.0)?;
        check_range("cbr_percent", s.cbr_percent, 2.0, 15.0)?;
        check_range("annual_movements", s.annual_movements, 100.0, 100_000.0)?;
        let class_layers =
            *std.classes
                .get(&s.class)
                .ok_or_else(|| AirfieldError::UnknownClass {
                    surface: s.name.clone(),
                    class: s.class.clone(),
                })?;
        let factor = design_factor(s.cbr_percent, s.annual_movements, std);
        // Scaled layers are checked against the layer range; a combination that leaves it fails here.
        let layers = Layers::new(
            class_layers.asphalt_mm * factor,
            class_layers.base_mm * factor,
            class_layers.subbase_mm * factor,
        )?;
        let area = s.length_m * s.width_m;
        let (a, b, sb) = layers.volumes_m3(area);
        formulas.push(Formula::new(
            &format!("{} area (m2)", s.name),
            format!(
                "length {:.2} x width {:.2} = {area:.3}",
                s.length_m, s.width_m
            ),
        ));
        formulas.push(Formula::new(
            &format!("{} design factor", s.name),
            format!(
                "(ref CBR {:.1} / CBR {:.1})^{:.2} x (movements {:.0} / ref {:.0})^{:.2} = {factor:.3}",
                std.ref_cbr_percent,
                s.cbr_percent,
                std.cbr_exponent,
                s.annual_movements,
                std.ref_annual_movements,
                std.movement_exponent
            ),
        ));
        formulas.push(Formula::new(
            &format!("{} layers (m3)", s.name),
            format!(
                "area {area:.3} x (asphalt {:.0} / base {:.0} / subbase {:.0} mm, class {:.0} / {:.0} / {:.0} x factor) / 1000 = {a:.3} / {b:.3} / {sb:.3}",
                layers.asphalt_mm,
                layers.base_mm,
                layers.subbase_mm,
                class_layers.asphalt_mm,
                class_layers.base_mm,
                class_layers.subbase_mm
            ),
        ));
        surfaces.push(SurfaceDesign {
            name: s.name.clone(),
            class: s.class.clone(),
            cbr_percent: s.cbr_percent,
            annual_movements: s.annual_movements,
            design_factor: factor,
            area_m2: area,
            layers,
            asphalt_m3: a,
            base_m3: b,
            subbase_m3: sb,
        });
    }
    let total_area_m2: f64 = surfaces.iter().map(|s| s.area_m2).sum();
    formulas.push(Formula::new(
        "total pavement area (m2)",
        format!("sum of surface areas = {total_area_m2:.3}"),
    ));
    Ok(Design {
        surfaces,
        total_area_m2,
        formulas,
    })
}

/// Indicative BOQ: layers summed over all surfaces, plus subgrade. Main quantity is total
/// pavement area in m².
pub fn boq(d: &Design, std: &Std) -> Result<Boq, AirfieldError> {
    let asphalt: f64 = d.surfaces.iter().map(|s| s.asphalt_m3).sum();
    let base: f64 = d.surfaces.iter().map(|s| s.base_m3).sum();
    let subbase: f64 = d.surfaces.iter().map(|s| s.subbase_m3).sum();
    let inputs = [
        BoqInput {
            item: "Asphalt surfacing".into(),
            quantity: asphalt,
            unit: "m3",
            rate_key: "rate_airfield_asphalt_per_m3",
        },
        BoqInput {
            item: "Base course".into(),
            quantity: base,
            unit: "m3",
            rate_key: "rate_airfield_base_per_m3",
        },
        BoqInput {
            item: "Subbase course".into(),
            quantity: subbase,
            unit: "m3",
            rate_key: "rate_airfield_subbase_per_m3",
        },
        BoqInput {
            item: "Subgrade preparation".into(),
            quantity: d.total_area_m2,
            unit: "m2",
            rate_key: "rate_subgrade_per_m2",
        },
    ];
    Ok(build_boq(&inputs, std, d.total_area_m2, "m2")?)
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
    inputs: &AirfieldInputs,
    set: &StandardsSet,
    today: Date,
) -> Result<Report, AirfieldError> {
    let std = Std::from_set(set)?;
    let design = design(inputs, &std)?;
    let boq = boq(&design, &std)?;
    let warnings = review_warnings(set, today);
    Ok(Report {
        name: inputs.name.clone(),
        standards_name: set.meta_text("name").unwrap_or("").to_string(),
        design,
        boq,
        warnings,
    })
}

pub fn to_json(r: &Report) -> Value {
    json!({
        "notice": { "concept_level": true, "caveat": CAVEAT, "not_checked": NOT_CHECKED },
        "airfield": r.name,
        "standards": r.standards_name,
        "total_area_m2": r.design.total_area_m2,
        "surfaces": r.design.surfaces.iter().map(|s| json!({
            "name": s.name, "class": s.class, "area_m2": s.area_m2,
            "cbr_percent": s.cbr_percent, "annual_movements": s.annual_movements,
            "design_factor": s.design_factor,
            "asphalt_mm": s.layers.asphalt_mm, "base_mm": s.layers.base_mm,
            "subbase_mm": s.layers.subbase_mm, "total_mm": s.layers.total_mm(),
            "asphalt_m3": s.asphalt_m3, "base_m3": s.base_m3, "subbase_m3": s.subbase_m3,
        })).collect::<Vec<_>>(),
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
    let mut s = format!(
        "AIRFIELD PAVEMENT: CONCEPT-LEVEL ESTIMATE ({})\n{CAVEAT}\n\n",
        r.name
    );
    s.push_str(
        "Surfaces (placeholder class thicknesses, scaled by a placeholder CBR and traffic rule)\n",
    );
    s.push_str(
        "  surface   class    area m2   CBR %  moves/yr  factor  asphalt mm  base mm  subbase mm  total mm\n",
    );
    for sf in &r.design.surfaces {
        s.push_str(&format!(
            "  {:<9} {:<8} {:>9.0}  {:>5.1}  {:>8.0}  {:>6.3}  {:>10.0}  {:>7.0}  {:>10.0}  {:>8.0}\n",
            sf.name,
            sf.class,
            sf.area_m2,
            sf.cbr_percent,
            sf.annual_movements,
            sf.design_factor,
            sf.layers.asphalt_mm,
            sf.layers.base_mm,
            sf.layers.subbase_mm,
            sf.layers.total_mm()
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
    fn runway_volumes_hand_calculated() {
        // Runway 1800 × 30 = 54 000 m², medium class 120 / 300 / 350 mm:
        // asphalt 6 480 m³, base 16 200 m³, subbase 18 900 m³.
        let std = Std::from_set(&set()).unwrap();
        let d = design(&AirfieldInputs::reference(), &std).unwrap();
        let rw = &d.surfaces[0];
        assert_eq!(rw.area_m2, 54_000.0);
        assert!((rw.asphalt_m3 - 6_480.0).abs() < 1e-6);
        assert!((rw.base_m3 - 16_200.0).abs() < 1e-6);
        assert!((rw.subbase_m3 - 18_900.0).abs() < 1e-6);
    }

    #[test]
    fn taxiway_uses_its_own_class() {
        // Taxiway 1200 × 15 = 18 000 m², light class 80 / 200 / 250 mm: asphalt 1 440 m³.
        let std = Std::from_set(&set()).unwrap();
        let d = design(&AirfieldInputs::reference(), &std).unwrap();
        let tw = &d.surfaces[1];
        assert_eq!(tw.class, "light");
        assert!((tw.asphalt_m3 - 1_440.0).abs() < 1e-6);
        assert!((d.total_area_m2 - 72_000.0).abs() < 1e-9);
    }

    #[test]
    fn unknown_class_is_rejected() {
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[0].class = "super".into();
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(AirfieldError::UnknownClass { .. })
        ));
    }

    #[test]
    fn boq_total_equals_sum_and_reports_per_m2() {
        let r = build(&AirfieldInputs::reference(), &set(), today()).unwrap();
        let sum: f64 = r.boq.lines.iter().map(|l| l.cost).sum();
        assert!((r.boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        assert!(
            (r.boq.cost_per_main_unit - tpt_civil_boq::round2(r.boq.total / 72_000.0)).abs() < 1e-9
        );
    }

    #[test]
    fn rejects_bad_dimensions() {
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[0].width_m = 0.0;
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(AirfieldError::Validation(_))
        ));
    }

    #[test]
    fn build_is_deterministic() {
        let a = build(&AirfieldInputs::reference(), &set(), today()).unwrap();
        let b = build(&AirfieldInputs::reference(), &set(), today()).unwrap();
        assert_eq!(a.design, b.design);
        assert_eq!(a.boq, b.boq);
    }

    #[test]
    fn reference_cbr_and_traffic_give_factor_one() {
        let std = Std::from_set(&set()).unwrap();
        let d = design(&AirfieldInputs::reference(), &std).unwrap();
        for s in &d.surfaces {
            assert!((s.design_factor - 1.0).abs() < 1e-12);
        }
        assert_eq!(DEFAULT_CBR_PERCENT, std.ref_cbr_percent);
        assert_eq!(DEFAULT_ANNUAL_MOVEMENTS, std.ref_annual_movements);
    }

    #[test]
    fn weaker_subgrade_thickens_the_layers() {
        // CBR 2.5 against the reference 5: factor (5 / 2.5)^0.5 = 1.41421.
        // Medium asphalt 120 mm x 1.41421 = 169.706 mm.
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[0].cbr_percent = 2.5;
        let r = build(&inputs, &set(), today()).unwrap();
        let rw = &r.design.surfaces[0];
        assert!((rw.design_factor - 2f64.sqrt()).abs() < 1e-9);
        assert!((rw.layers.asphalt_mm - 120.0 * 2f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn more_traffic_thickens_the_layers() {
        // 50 000 movements against the reference 5 000: factor 10^0.1 = 1.25893.
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[0].annual_movements = 50_000.0;
        let r = build(&inputs, &set(), today()).unwrap();
        assert!((r.design.surfaces[0].design_factor - 10f64.powf(0.1)).abs() < 1e-9);
        assert!(r.design.surfaces[0].layers.subbase_mm > 350.0);
    }

    #[test]
    fn cbr_and_traffic_out_of_range_are_rejected() {
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[0].cbr_percent = 1.0;
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(AirfieldError::Validation(_))
        ));
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[1].annual_movements = 50.0;
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(AirfieldError::Validation(_))
        ));
    }

    #[test]
    fn a_layer_outside_its_range_is_rejected_not_clipped() {
        // Light asphalt 80 mm x (5 / 15)^0.5 x (100 / 5000)^0.1 is below the 50 mm minimum.
        let mut inputs = AirfieldInputs::reference();
        inputs.surfaces[1].cbr_percent = 15.0;
        inputs.surfaces[1].annual_movements = 100.0;
        assert!(matches!(
            build(&inputs, &set(), today()),
            Err(AirfieldError::Validation(_))
        ));
    }
}
