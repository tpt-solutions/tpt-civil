//! Concept-level retaining wall: a reinforced cantilever or an unreinforced gravity wall.
//!
//! Port of `apps/tpt-civil-retaining-wall/src/RetainingWallModel.js` (spec 5). Concept-level only:
//! sliding, overturning, bearing, stability, settlement and drainage are NOT checked.

pub mod report;

use std::collections::BTreeMap;

use tpt_civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use tpt_civil_core::validate::{check_choice, check_range};
use tpt_civil_core::{AssetModel, ValidationError};
use tpt_civil_standards::{Formula, StandardsError, StandardsSet};

/// The NZ standards file, compiled in so that the model is deterministic and needs no file I/O.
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

pub const WALL_TYPES: [&str; 2] = ["cantilever", "gravity"];

pub const HEIGHT_RANGE_M: (f64, f64) = (0.5, 12.0);
pub const LENGTH_RANGE_M: (f64, f64) = (1.0, 5000.0);
pub const SURCHARGE_RANGE_KPA: (f64, f64) = (0.0, 50.0);
/// Backfill slope above level, degrees. Must also stay below the friction angle (checked in
/// `derive_from_raw`, which knows the standards).
pub const BACKFILL_SLOPE_RANGE_DEG: (f64, f64) = (0.0, 20.0);
/// Front-face batter of a cantilever stem, as a fraction of the total wall height.
pub const BATTER_MAX_RATIO: f64 = 0.1;
/// Unit weight of water, kN/m3. A physical constant, not a region value.
pub const UNIT_WEIGHT_WATER_KN_M3: f64 = 9.81;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WallType {
    Cantilever,
    Gravity,
}

impl WallType {
    pub fn as_str(self) -> &'static str {
        match self {
            WallType::Cantilever => "cantilever",
            WallType::Gravity => "gravity",
        }
    }
}

/// Unvalidated input. `None` means "use the default" (spec 5.2).
///
/// Also the `--input` file format: a flat TOML file with these keys (see `examples/`).
/// Unknown keys are an error, so a misspelt key is reported rather than ignored.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawParams {
    pub wall_type: Option<String>,
    pub height_m: Option<f64>,
    pub length_m: Option<f64>,
    pub surcharge_kpa: Option<f64>,
    /// Optional. Backfill slope above level, degrees. Default 0 (level).
    pub backfill_slope_deg: Option<f64>,
    /// Optional. Depth from the top of the retained ground to the water table, metres.
    /// Default: no groundwater.
    pub water_table_depth_m: Option<f64>,
    /// Optional. Front-face batter of a cantilever stem, metres. Default 0.
    pub batter_m: Option<f64>,
}

impl RawParams {
    /// Read the `--input` file format. Missing keys take their defaults.
    pub fn from_toml_str(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| tpt_civil_cli::input_error(&e))
    }
}

/// Validated parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    pub wall_type: WallType,
    pub height_m: f64,
    pub length_m: f64,
    pub surcharge_kpa: f64,
    pub backfill_slope_deg: f64,
    pub water_table_depth_m: Option<f64>,
    pub batter_m: f64,
}

/// Standards values used by the model, typed. Built from a `StandardsSet`.
#[derive(Debug, Clone, PartialEq)]
pub struct Standards {
    /// Currency and tax basis from the region profile, printed on the BOQ.
    pub currency_label: String,
    /// Label used in the BOQ, e.g. "N32 (f'c = 32 MPa)".
    pub concrete_label: String,
    pub soil_unit_weight_kn_m3: f64,
    pub active_earth_coefficient_ka: f64,
    pub load_factor_earth: f64,
    pub rebar_kg_per_m3: f64,
    pub min_stem_thickness_m: f64,
    pub min_base_thickness_m: f64,
    pub wall_thickness_ratio: f64,
    pub cantilever_base_ratio: f64,
    pub gravity_base_ratio: f64,
    pub gravity_top_width_m: f64,
    pub excavation_width_allowance_m: f64,
    pub excavation_depth_allowance_m: f64,
    /// Unit rates keyed by the `rate_*` names in the standards file.
    pub rates: BTreeMap<String, f64>,
}

impl Standards {
    pub fn from_set(set: &StandardsSet) -> Result<Self, StandardsError> {
        let rates = set
            .values
            .keys()
            .filter(|k| k.starts_with("rate_"))
            .map(|k| Ok((k.clone(), set.value(k)?)))
            .collect::<Result<BTreeMap<_, _>, StandardsError>>()?;
        Ok(Standards {
            currency_label: set.currency_label(),
            concrete_label: set
                .meta_text("concrete_grade")
                .ok_or_else(|| StandardsError::Missing {
                    key: "meta.concrete_grade".into(),
                })?
                .to_string(),
            soil_unit_weight_kn_m3: set.value("soil_unit_weight_kn_m3")?,
            active_earth_coefficient_ka: set.value("active_earth_coefficient_ka")?,
            load_factor_earth: set.value("load_factor_earth")?,
            rebar_kg_per_m3: set.value("rebar_kg_per_m3")?,
            min_stem_thickness_m: set.value("min_stem_thickness_m")?,
            min_base_thickness_m: set.value("min_base_thickness_m")?,
            wall_thickness_ratio: set.value("wall_thickness_ratio")?,
            cantilever_base_ratio: set.value("cantilever_base_ratio")?,
            gravity_base_ratio: set.value("gravity_base_ratio")?,
            gravity_top_width_m: set.value("gravity_top_width_m")?,
            excavation_width_allowance_m: set.value("excavation_width_allowance_m")?,
            excavation_depth_allowance_m: set.value("excavation_depth_allowance_m")?,
            rates,
        })
    }
}

impl RateCatalogue for Standards {
    fn currency_label(&self) -> String {
        self.currency_label.clone()
    }
    fn unit_rate(&self, key: &str) -> Option<f64> {
        self.rates.get(key).copied()
    }
}

/// Derived quantities. All in SI units named by the field suffix.
#[derive(Debug, Clone, PartialEq)]
pub struct Derived {
    pub wall_type: WallType,
    pub retained_height_m: f64,
    pub total_height_m: f64,
    pub length_m: f64,
    pub stem_thickness_m: f64,
    pub base_width_m: f64,
    pub base_thickness_m: f64,
    pub face_area_m2: f64,
    pub concrete_m3: f64,
    pub rebar_t: f64,
    pub formwork_m2: f64,
    pub excavation_m3: f64,
    pub drain_m: f64,
    /// Horizontal earth thrust including surcharge, kN per m of wall.
    pub earth_thrust_kn_per_m: f64,
    /// Horizontal water thrust below the water table, kN per m of wall. Zero with no groundwater.
    pub groundwater_thrust_kn_per_m: f64,
    /// Horizontal earth-pressure coefficient actually used (sloping backfill applied).
    pub ka_effective: f64,
    /// Earth and water thrust times the earth load factor (the profile has no separate water
    /// factor, so water uses the earth factor).
    pub ultimate_thrust_kn_per_m: f64,
    /// The steps behind the numbers above, for `--explain`.
    pub formulas: Vec<Formula>,
}

/// The steps behind each derived number, with the inputs substituted in (for `--explain`).
/// Reads the values `derive` has already computed, so the arithmetic is shown as used.
fn formulas(p: &Params, s: &Standards, d: &Derived) -> Vec<Formula> {
    let h = p.height_m;
    let l = p.length_m;
    let mut f = Vec::new();
    let cantilever = p.wall_type == WallType::Cantilever;
    if cantilever {
        f.push(Formula::new(
            "stem thickness (m)",
            format!(
                "max(min {:.3}, H {:.2} x ratio {:.3}) = {:.3}",
                s.min_stem_thickness_m, h, s.wall_thickness_ratio, d.stem_thickness_m
            ),
        ));
        f.push(Formula::new(
            "base width (m)",
            format!(
                "base ratio {:.3} x H {:.2} = {:.3}",
                s.cantilever_base_ratio, h, d.base_width_m
            ),
        ));
        f.push(Formula::new(
            "base thickness (m)",
            format!(
                "max(min {:.3}, H {:.2} x ratio {:.3}) = {:.3}",
                s.min_base_thickness_m, h, s.wall_thickness_ratio, d.base_thickness_m
            ),
        ));
        f.push(Formula::new(
            "total height (m)",
            format!(
                "H {:.2} + base thickness {:.3} = {:.3}",
                h, d.base_thickness_m, d.total_height_m
            ),
        ));
    } else {
        f.push(Formula::new(
            "base width (m)",
            format!(
                "base ratio {:.3} x H {:.2} = {:.3}",
                s.gravity_base_ratio, h, d.base_width_m
            ),
        ));
        f.push(Formula::new(
            "stem top width (m)",
            format!("gravity top width = {:.3}", d.stem_thickness_m),
        ));
    }
    f.push(Formula::new(
        "face area (m2)",
        format!(
            "total height {:.3} x length {:.2} = {:.3}",
            d.total_height_m, l, d.face_area_m2
        ),
    ));
    f.push(Formula::new(
        "concrete (m3)",
        format!(
            "(stem area + base area) x length {:.2} = {:.3}",
            l, d.concrete_m3
        ),
    ));
    if cantilever {
        f.push(Formula::new(
            "rebar (t)",
            format!(
                "concrete {:.3} m3 x {:.1} kg/m3 / 1000 = {:.3}",
                d.concrete_m3, s.rebar_kg_per_m3, d.rebar_t
            ),
        ));
    }
    f.push(Formula::new(
        "formwork (m2)",
        format!("face area {:.3} x 2 = {:.3}", d.face_area_m2, d.formwork_m2),
    ));
    f.push(Formula::new(
        "excavation (m3)",
        format!(
            "(base {:.3} + width allowance {:.2}) x (total height {:.3} + depth allowance {:.2}) x length {:.2} = {:.3}",
            d.base_width_m,
            s.excavation_width_allowance_m,
            d.total_height_m,
            s.excavation_depth_allowance_m,
            l,
            d.excavation_m3
        ),
    ));
    f.push(Formula::new(
        "drainage (m)",
        format!("length {:.2} = {:.2}", l, d.drain_m),
    ));
    f.push(Formula::new(
        "Ka used (-)",
        format!(
            "level Ka {:.3} (slope {:.1} deg) = {:.3}",
            s.active_earth_coefficient_ka, p.backfill_slope_deg, d.ka_effective
        ),
    ));
    let gamma = s.soil_unit_weight_kn_m3;
    let ka = d.ka_effective;
    let q = p.surcharge_kpa;
    match p.water_table_depth_m {
        None => f.push(Formula::new(
            "earth thrust (kN/m)",
            format!(
                "0.5 x {:.3} x {:.2} x {:.2}^2 + {:.3} x {:.2} x {:.2} = {:.3}",
                ka, gamma, h, ka, q, h, d.earth_thrust_kn_per_m
            ),
        )),
        Some(dw) => {
            let w = h - dw;
            let sub = gamma - UNIT_WEIGHT_WATER_KN_M3;
            f.push(Formula::new(
                "earth thrust (kN/m)",
                format!(
                    "water table {:.2} m, submerged height {:.2} m: 0.5 x {:.3} x {:.2} x {:.2}^2 + {:.3} x {:.2} x {:.2} x {:.2} + 0.5 x {:.3} x {:.2} x {:.2}^2 + {:.3} x {:.2} x {:.2} = {:.3}",
                    dw, w, ka, gamma, dw, ka, gamma, dw, w, ka, sub, w, ka, q, h, d.earth_thrust_kn_per_m
                ),
            ));
            f.push(Formula::new(
                "groundwater thrust (kN/m)",
                format!(
                    "0.5 x {:.2} x {:.2}^2 = {:.3}",
                    UNIT_WEIGHT_WATER_KN_M3, w, d.groundwater_thrust_kn_per_m
                ),
            ));
        }
    }
    f.push(Formula::new(
        "ultimate thrust (kN/m)",
        format!(
            "(earth {:.3} + groundwater {:.3}) x load factor {:.2} = {:.3}",
            d.earth_thrust_kn_per_m,
            d.groundwater_thrust_kn_per_m,
            s.load_factor_earth,
            d.ultimate_thrust_kn_per_m
        ),
    ));
    f
}

/// Friction angle, radians, implied by a level-ground Rankine coefficient:
/// Ka = (1 - sin phi) / (1 + sin phi).
pub fn friction_angle_from_ka(ka: f64) -> f64 {
    ((1.0 - ka) / (1.0 + ka)).asin()
}

/// Horizontal earth-pressure coefficient for a backfill sloping `slope_deg` above level (Rankine).
/// The pressure acts parallel to the slope, so its horizontal part is Ka(beta) * cos(beta).
/// Returns `ka` unchanged for level backfill, so the default results are exact.
pub fn sloping_backfill_ka(ka: f64, slope_deg: f64) -> f64 {
    if slope_deg == 0.0 {
        return ka;
    }
    let cos_phi = friction_angle_from_ka(ka).cos();
    let cos_b = slope_deg.to_radians().cos();
    let root = (cos_b * cos_b - cos_phi * cos_phi).sqrt();
    let k_slope = cos_b * (cos_b - root) / (cos_b + root);
    k_slope * cos_b
}

/// The retaining wall domain model.
pub struct RetainingWall;

impl AssetModel for RetainingWall {
    type Raw = RawParams;
    type Params = Params;
    type Standards = Standards;
    type Derived = Derived;

    /// Defaults (spec 5.2): cantilever, 3.0 m high, 30 m long, 10 kPa surcharge.
    /// Out-of-range values are rejected, not clamped.
    fn validate(raw: RawParams) -> Result<Params, ValidationError> {
        let wall_type = match raw.wall_type.as_deref() {
            None => WallType::Cantilever,
            Some(s) => match check_choice("wall_type", s, &WALL_TYPES)? {
                "gravity" => WallType::Gravity,
                _ => WallType::Cantilever,
            },
        };
        let height_m = check_range(
            "height_m",
            raw.height_m.unwrap_or(3.0),
            HEIGHT_RANGE_M.0,
            HEIGHT_RANGE_M.1,
        )?;
        let water_table_depth_m = match raw.water_table_depth_m {
            None => None,
            Some(d) => Some(check_range("water_table_depth_m", d, 0.0, height_m)?),
        };
        Ok(Params {
            wall_type,
            height_m,
            length_m: check_range(
                "length_m",
                raw.length_m.unwrap_or(30.0),
                LENGTH_RANGE_M.0,
                LENGTH_RANGE_M.1,
            )?,
            surcharge_kpa: check_range(
                "surcharge_kpa",
                raw.surcharge_kpa.unwrap_or(10.0),
                SURCHARGE_RANGE_KPA.0,
                SURCHARGE_RANGE_KPA.1,
            )?,
            backfill_slope_deg: check_range(
                "backfill_slope_deg",
                raw.backfill_slope_deg.unwrap_or(0.0),
                BACKFILL_SLOPE_RANGE_DEG.0,
                BACKFILL_SLOPE_RANGE_DEG.1,
            )?,
            water_table_depth_m,
            batter_m: check_range(
                "batter_m",
                raw.batter_m.unwrap_or(0.0),
                0.0,
                BATTER_MAX_RATIO * height_m,
            )?,
        })
    }

    /// Pure: same parameters and standards give the same result.
    fn derive(p: &Params, s: &Standards) -> Derived {
        let h = p.height_m;
        let l = p.length_m;
        let (stem, base, base_thk) = match p.wall_type {
            WallType::Cantilever => (
                s.min_stem_thickness_m.max(h * s.wall_thickness_ratio),
                s.cantilever_base_ratio * h,
                s.min_base_thickness_m.max(h * s.wall_thickness_ratio),
            ),
            WallType::Gravity => (s.gravity_top_width_m, s.gravity_base_ratio * h, 0.0),
        };
        let cantilever = p.wall_type == WallType::Cantilever;
        let total_height = if cantilever { h + base_thk } else { h };

        // Stem as a trapezoid: a rectangle when there is no batter (cantilever), or from the
        // top width to the base (gravity). The batter only applies to cantilever stems.
        let batter = if cantilever { p.batter_m } else { 0.0 };
        let stem_area = if cantilever {
            ((stem + (stem + batter)) / 2.0) * h
        } else {
            ((base + stem) / 2.0) * h
        };
        let base_area = if cantilever { base * base_thk } else { 0.0 };
        let concrete_m3 = (stem_area + base_area) * l;
        let face_area_m2 = total_height * l;

        let ka = sloping_backfill_ka(s.active_earth_coefficient_ka, p.backfill_slope_deg);
        let gamma = s.soil_unit_weight_kn_m3;
        // Without groundwater the soil-only expression is used unchanged, so default results
        // are exact. With a water table at depth d: soil above it (dry), soil below it
        // (submerged, gamma - gamma_w) plus water thrust on the submerged height w = h - d.
        let (earth_thrust, groundwater_thrust) = match p.water_table_depth_m {
            None => (0.5 * ka * gamma * h * h + ka * p.surcharge_kpa * h, 0.0),
            Some(d) => {
                let w = h - d;
                let submerged = gamma - UNIT_WEIGHT_WATER_KN_M3;
                let soil = 0.5 * ka * gamma * d * d
                    + ka * gamma * d * w
                    + 0.5 * ka * submerged * w * w
                    + ka * p.surcharge_kpa * h;
                (soil, 0.5 * UNIT_WEIGHT_WATER_KN_M3 * w * w)
            }
        };

        let mut d = Derived {
            wall_type: p.wall_type,
            retained_height_m: h,
            total_height_m: total_height,
            length_m: l,
            stem_thickness_m: stem,
            base_width_m: base,
            base_thickness_m: base_thk,
            face_area_m2,
            concrete_m3,
            rebar_t: if cantilever {
                concrete_m3 * s.rebar_kg_per_m3 / 1000.0
            } else {
                0.0
            },
            formwork_m2: face_area_m2 * 2.0,
            excavation_m3: (base + s.excavation_width_allowance_m)
                * (total_height + s.excavation_depth_allowance_m)
                * l,
            drain_m: l,
            earth_thrust_kn_per_m: earth_thrust,
            groundwater_thrust_kn_per_m: groundwater_thrust,
            ka_effective: ka,
            ultimate_thrust_kn_per_m: (earth_thrust + groundwater_thrust) * s.load_factor_earth,
            formulas: Vec::new(),
        };
        d.formulas = formulas(p, s, &d);
        d
    }
}

/// Indicative BOQ: five lines (spec 5.5), totals, and cost per m² of face.
pub fn boq(d: &Derived, s: &Standards) -> Result<Boq, BoqError> {
    let inputs = [
        BoqInput {
            item: "Excavation".into(),
            quantity: d.excavation_m3,
            unit: "m3",
            rate_key: "rate_excavation_per_m3",
        },
        BoqInput {
            item: format!("Concrete {}", s.concrete_label),
            quantity: d.concrete_m3,
            unit: "m3",
            rate_key: "rate_concrete_per_m3",
        },
        BoqInput {
            item: "Formwork".into(),
            quantity: d.formwork_m2,
            unit: "m2",
            rate_key: "rate_formwork_per_m2",
        },
        BoqInput {
            item: "Reinforcement".into(),
            quantity: d.rebar_t,
            unit: "t",
            rate_key: "rate_rebar_per_t",
        },
        BoqInput {
            item: "Subsoil drain".into(),
            quantity: d.drain_m,
            unit: "m",
            rate_key: "rate_drain_per_m",
        },
    ];
    build_boq(&inputs, s, d.face_area_m2, "m2")
}

/// Validate and derive in one step.
pub fn derive_from_raw(
    raw: RawParams,
    s: &Standards,
) -> Result<(Params, Derived), ValidationError> {
    let p = RetainingWall::validate(raw)?;
    // The slope must stay below the friction angle the coefficient implies; the standards
    // decide that limit, so this check cannot live in `validate`.
    let phi_deg = friction_angle_from_ka(s.active_earth_coefficient_ka).to_degrees();
    check_range("backfill_slope_deg", p.backfill_slope_deg, 0.0, phi_deg)?;
    let d = RetainingWall::derive(&p, s);
    Ok((p, d))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn std_() -> Standards {
        Standards::from_set(&reference_standards().unwrap()).unwrap()
    }

    fn cant(h: f64, l: f64) -> Derived {
        let raw = RawParams {
            wall_type: Some("cantilever".into()),
            height_m: Some(h),
            length_m: Some(l),
            surcharge_kpa: Some(0.0),
            backfill_slope_deg: None,
            water_table_depth_m: None,
            batter_m: None,
        };
        derive_from_raw(raw, &std_()).unwrap().1
    }

    fn grav(h: f64, l: f64) -> Derived {
        let raw = RawParams {
            wall_type: Some("gravity".into()),
            height_m: Some(h),
            length_m: Some(l),
            surcharge_kpa: Some(0.0),
            backfill_slope_deg: None,
            water_table_depth_m: None,
            batter_m: None,
        };
        derive_from_raw(raw, &std_()).unwrap().1
    }

    #[test]
    fn defaults_match_the_spec() {
        let p = RetainingWall::validate(RawParams::default()).unwrap();
        assert_eq!(p.wall_type, WallType::Cantilever);
        assert_eq!((p.height_m, p.length_m, p.surcharge_kpa), (3.0, 30.0, 10.0));
    }

    #[test]
    fn rejects_out_of_range_rather_than_clamping() {
        let too_tall = RawParams {
            height_m: Some(99.0),
            ..Default::default()
        };
        let err = RetainingWall::validate(too_tall).unwrap_err();
        assert!(matches!(
            err,
            ValidationError::OutOfRange {
                field: "height_m",
                ..
            }
        ));
        assert!(err.to_string().contains("height_m"));

        let negative_length = RawParams {
            length_m: Some(-5.0),
            ..Default::default()
        };
        assert!(matches!(
            RetainingWall::validate(negative_length),
            Err(ValidationError::OutOfRange {
                field: "length_m",
                ..
            })
        ));
        let surcharge = RawParams {
            surcharge_kpa: Some(51.0),
            backfill_slope_deg: None,
            water_table_depth_m: None,
            batter_m: None,
            ..Default::default()
        };
        assert!(RetainingWall::validate(surcharge).is_err());
    }

    #[test]
    fn rejects_unknown_wall_type_and_non_finite_numbers() {
        let bored = RawParams {
            wall_type: Some("bored".into()),
            ..Default::default()
        };
        assert!(matches!(
            RetainingWall::validate(bored),
            Err(ValidationError::InvalidChoice {
                field: "wall_type",
                ..
            })
        ));
        let nan = RawParams {
            height_m: Some(f64::NAN),
            ..Default::default()
        };
        assert!(matches!(
            RetainingWall::validate(nan),
            Err(ValidationError::NotFinite { .. })
        ));
    }

    #[test]
    fn accepts_both_range_bounds() {
        let raw = RawParams {
            height_m: Some(12.0),
            length_m: Some(1.0),
            surcharge_kpa: Some(50.0),
            backfill_slope_deg: None,
            water_table_depth_m: None,
            batter_m: None,
            ..Default::default()
        };
        assert!(RetainingWall::validate(raw).is_ok());
    }

    // Hand-calculated values (H = 3 m, L = 10 m, cantilever):
    // stem = max(0.2, 0.3) = 0.3; base = 0.6 * 3 = 1.8; base thickness = max(0.3, 0.3) = 0.3;
    // total height = 3.3.
    #[test]
    fn cantilever_geometry_hand_calculated() {
        let d = cant(3.0, 10.0);
        assert!((d.stem_thickness_m - 0.3).abs() < 1e-12);
        assert!((d.base_width_m - 1.8).abs() < 1e-12);
        assert!((d.base_thickness_m - 0.3).abs() < 1e-12);
        assert!((d.total_height_m - 3.3).abs() < 1e-12);
    }

    #[test]
    fn cantilever_minimum_stem_and_base_thickness_apply_on_short_walls() {
        // H = 1: H/10 = 0.1, so the minimums (0.2 stem, 0.3 base) govern.
        let d = cant(1.0, 10.0);
        assert!((d.stem_thickness_m - 0.2).abs() < 1e-12);
        assert!((d.base_thickness_m - 0.3).abs() < 1e-12);
        assert!((d.total_height_m - 1.3).abs() < 1e-12);
    }

    // Hand-calculated quantities (H = 3, L = 10, cantilever):
    // concrete = (0.3*3 + 1.8*0.3) * 10 = (0.9 + 0.54) * 10 = 14.4 m3
    // face = 3.3 * 10 = 33 m2; formwork = 66 m2
    // excavation = (1.8 + 0.5) * (3.3 + 0.3) * 10 = 2.3 * 3.6 * 10 = 82.8 m3
    // rebar = 14.4 * 110 / 1000 = 1.584 t; drain = 10 m
    #[test]
    fn derived_quantities_match_hand_calculation() {
        let d = cant(3.0, 10.0);
        assert!((d.concrete_m3 - 14.4).abs() < 1e-9);
        assert!((d.face_area_m2 - 33.0).abs() < 1e-9);
        assert!((d.formwork_m2 - 66.0).abs() < 1e-9);
        assert!((d.excavation_m3 - 82.8).abs() < 1e-9);
        assert!((d.rebar_t - 1.584).abs() < 1e-9);
        assert!((d.drain_m - 10.0).abs() < 1e-12);
    }

    // Earth thrust (H = 3, surcharge 10 kPa): 0.5 * (1/3) * 18 * 9 + (1/3) * 10 * 3 = 27 + 10 = 37 kN/m.
    // Ultimate = 37 * 1.35 = 49.95 kN/m.
    #[test]
    fn earth_thrust_hand_calculated() {
        let raw = RawParams {
            height_m: Some(3.0),
            surcharge_kpa: Some(10.0),
            backfill_slope_deg: None,
            water_table_depth_m: None,
            batter_m: None,
            ..Default::default()
        };
        let d = derive_from_raw(raw, &std_()).unwrap().1;
        assert!((d.earth_thrust_kn_per_m - 37.0).abs() < 1e-9);
        assert!((d.ultimate_thrust_kn_per_m - 49.95).abs() < 1e-9);
    }

    #[test]
    fn gravity_geometry_and_no_reinforcement() {
        // H = 4: base = 0.55 * 4 = 2.2, no base slab, total height 4, top width 0.3.
        let d = grav(4.0, 10.0);
        assert!((d.base_width_m - 2.2).abs() < 1e-12);
        assert_eq!(d.base_thickness_m, 0.0);
        assert!((d.total_height_m - 4.0).abs() < 1e-12);
        assert!((d.stem_thickness_m - 0.3).abs() < 1e-12);
        assert_eq!(d.rebar_t, 0.0);
        // Trapezoid: ((2.2 + 0.3)/2) * 4 = 5.0 m2 per m, times 10 m = 50 m3.
        assert!((d.concrete_m3 - 50.0).abs() < 1e-9);
    }

    #[test]
    fn surcharge_adds_thrust_and_thrust_scales_with_height_squared_without_it() {
        let s = std_();
        let base = |h: f64, q: f64| {
            derive_from_raw(
                RawParams {
                    height_m: Some(h),
                    surcharge_kpa: Some(q),
                    backfill_slope_deg: None,
                    water_table_depth_m: None,
                    batter_m: None,
                    ..Default::default()
                },
                &s,
            )
            .unwrap()
            .1
            .earth_thrust_kn_per_m
        };
        assert!((base(4.0, 0.0) / base(2.0, 0.0) - 4.0).abs() < 1e-9);
        assert!(base(3.0, 20.0) > base(3.0, 0.0));
    }

    #[test]
    fn boq_total_equals_sum_of_lines_and_has_five_lines() {
        let s = std_();
        let d = cant(3.0, 30.0);
        let boq = boq(&d, &s).unwrap();
        assert_eq!(boq.lines.len(), 5);
        let sum: f64 = boq.lines.iter().map(|l| l.cost).sum();
        assert!((boq.total - tpt_civil_boq::round2(sum)).abs() < 1e-9);
        assert!(boq.lines.iter().all(|l| l.cost.is_finite()));
        assert!(boq.cost_per_main_unit > 0.0);
        assert_eq!(boq.lines[1].item, "Concrete C32 (f'c = 32 MPa)");
    }

    #[test]
    fn derive_is_deterministic() {
        let s = std_();
        let a = derive_from_raw(RawParams::default(), &s).unwrap();
        let b = derive_from_raw(RawParams::default(), &s).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn standards_are_typed_and_cover_every_rate() {
        let s = std_();
        assert_eq!(s.rates.len(), 5);
        assert_eq!(s.unit_rate("rate_concrete_per_m3"), Some(450.0));
        assert_eq!(s.unit_rate("rate_unknown"), None);
    }
}

#[cfg(test)]
mod sloping_water_batter_tests {
    use super::*;

    fn std_() -> Standards {
        Standards::from_set(&reference_standards().unwrap()).unwrap()
    }

    fn raw(h: f64) -> RawParams {
        RawParams {
            wall_type: Some("cantilever".into()),
            height_m: Some(h),
            length_m: Some(30.0),
            surcharge_kpa: Some(0.0),
            ..Default::default()
        }
    }

    #[test]
    fn level_backfill_gives_the_standards_coefficient_exactly() {
        let s = std_();
        assert_eq!(
            sloping_backfill_ka(s.active_earth_coefficient_ka, 0.0),
            s.active_earth_coefficient_ka
        );
    }

    #[test]
    fn sloping_backfill_matches_a_hand_check_at_10_degrees() {
        // Rankine, phi = 30 deg (implied by Ka = 1/3): Ka(10 deg) * cos(10 deg) = 0.344210.
        let s = std_();
        let ka = sloping_backfill_ka(s.active_earth_coefficient_ka, 10.0);
        assert!((ka - 0.344210).abs() < 1e-5, "got {ka}");
    }

    #[test]
    fn a_steeper_slope_raises_the_thrust() {
        let s = std_();
        let flat = derive_from_raw(raw(3.0), &s).unwrap().1;
        let sloped = derive_from_raw(
            RawParams {
                backfill_slope_deg: Some(15.0),
                ..raw(3.0)
            },
            &s,
        )
        .unwrap()
        .1;
        assert!(sloped.earth_thrust_kn_per_m > flat.earth_thrust_kn_per_m);
        assert!(sloped.ka_effective > flat.ka_effective);
    }

    #[test]
    fn slope_at_or_above_the_friction_angle_is_rejected() {
        let mut s = std_();
        // Ka = 0.5 implies phi of about 19.5 deg, so a 20 deg slope is outside the limit.
        s.active_earth_coefficient_ka = 0.5;
        let err = derive_from_raw(
            RawParams {
                backfill_slope_deg: Some(20.0),
                ..raw(3.0)
            },
            &s,
        )
        .unwrap_err();
        assert!(err.to_string().contains("backfill_slope_deg"), "{err}");
    }

    #[test]
    fn water_at_the_base_gives_the_dry_thrust_and_no_water_load() {
        let s = std_();
        let dry = derive_from_raw(raw(3.0), &s).unwrap().1;
        let at_base = derive_from_raw(
            RawParams {
                water_table_depth_m: Some(3.0),
                ..raw(3.0)
            },
            &s,
        )
        .unwrap()
        .1;
        assert!((at_base.earth_thrust_kn_per_m - dry.earth_thrust_kn_per_m).abs() < 1e-9);
        assert_eq!(at_base.groundwater_thrust_kn_per_m, 0.0);
    }

    #[test]
    fn fully_submerged_wall_carries_submerged_soil_and_water() {
        let s = std_();
        let h = 3.0;
        let d = derive_from_raw(
            RawParams {
                water_table_depth_m: Some(0.0),
                ..raw(h)
            },
            &s,
        )
        .unwrap()
        .1;
        let ka = s.active_earth_coefficient_ka;
        let gamma = s.soil_unit_weight_kn_m3;
        let expect_soil = 0.5 * ka * (gamma - UNIT_WEIGHT_WATER_KN_M3) * h * h;
        let expect_water = 0.5 * UNIT_WEIGHT_WATER_KN_M3 * h * h;
        assert!(
            (d.earth_thrust_kn_per_m - expect_soil).abs() < 1e-9,
            "{}",
            d.earth_thrust_kn_per_m
        );
        assert!((d.groundwater_thrust_kn_per_m - expect_water).abs() < 1e-9);
        assert!(
            (d.ultimate_thrust_kn_per_m - (expect_soil + expect_water) * s.load_factor_earth).abs()
                < 1e-9
        );
    }

    #[test]
    fn water_depth_outside_the_wall_height_is_rejected() {
        let s = std_();
        assert!(derive_from_raw(
            RawParams {
                water_table_depth_m: Some(3.5),
                ..raw(3.0)
            },
            &s
        )
        .is_err());
        assert!(derive_from_raw(
            RawParams {
                water_table_depth_m: Some(-0.1),
                ..raw(3.0)
            },
            &s
        )
        .is_err());
    }

    #[test]
    fn batter_adds_stem_concrete_to_a_cantilever() {
        let s = std_();
        let plain = derive_from_raw(raw(3.0), &s).unwrap().1;
        let battered = derive_from_raw(
            RawParams {
                batter_m: Some(0.1),
                ..raw(3.0)
            },
            &s,
        )
        .unwrap()
        .1;
        // Stem 0.3 m at top, 0.4 m at base, 3 m high, 30 m long: (0.3 + 0.4) / 2 * 3 * 30 minus 0.3 * 3 * 30.
        let extra = battered.concrete_m3 - plain.concrete_m3;
        assert!((extra - 0.15 * 30.0).abs() < 1e-9, "extra {extra}");
    }

    #[test]
    fn batter_is_limited_to_a_tenth_of_the_height() {
        let s = std_();
        assert!(derive_from_raw(
            RawParams {
                batter_m: Some(0.31),
                ..raw(3.0)
            },
            &s
        )
        .is_err());
        assert!(derive_from_raw(
            RawParams {
                batter_m: Some(0.3),
                ..raw(3.0)
            },
            &s
        )
        .is_ok());
    }

    #[test]
    fn batter_on_a_gravity_wall_is_ignored_with_a_warning() {
        let set = reference_standards().unwrap();
        let today = tpt_civil_standards::Date::parse("2026-12-23").unwrap();
        let r = crate::report::build_report(
            RawParams {
                wall_type: Some("gravity".into()),
                batter_m: Some(0.1),
                ..raw(3.0)
            },
            &set,
            today,
        )
        .unwrap();
        assert!(r
            .warnings
            .iter()
            .any(|w| w.contains("batter applies to cantilever")));
    }
}
