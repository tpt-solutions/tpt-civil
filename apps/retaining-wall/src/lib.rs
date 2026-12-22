//! Concept-level retaining wall: a reinforced cantilever or an unreinforced gravity wall.
//!
//! Port of `apps/retaining-wall/src/RetainingWallModel.js` (spec 5). Concept-level only:
//! sliding, overturning, bearing, stability, settlement and drainage are NOT checked.

pub mod report;

use std::collections::BTreeMap;

use civil_boq::{build_boq, Boq, BoqError, BoqInput, RateCatalogue};
use civil_core::validate::{check_choice, check_range};
use civil_core::{AssetModel, ValidationError};
use civil_standards::{StandardsError, StandardsSet};

/// The NZ standards file, compiled in so that the model is deterministic and needs no file I/O.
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

pub const WALL_TYPES: [&str; 2] = ["cantilever", "gravity"];

pub const HEIGHT_RANGE_M: (f64, f64) = (0.5, 12.0);
pub const LENGTH_RANGE_M: (f64, f64) = (1.0, 5000.0);
pub const SURCHARGE_RANGE_KPA: (f64, f64) = (0.0, 50.0);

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
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RawParams {
    pub wall_type: Option<String>,
    pub height_m: Option<f64>,
    pub length_m: Option<f64>,
    pub surcharge_kpa: Option<f64>,
}

/// Validated parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    pub wall_type: WallType,
    pub height_m: f64,
    pub length_m: f64,
    pub surcharge_kpa: f64,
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
    pub earth_thrust_kn_per_m: f64,
    pub ultimate_thrust_kn_per_m: f64,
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
        Ok(Params {
            wall_type,
            height_m: check_range(
                "height_m",
                raw.height_m.unwrap_or(3.0),
                HEIGHT_RANGE_M.0,
                HEIGHT_RANGE_M.1,
            )?,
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

        // Stem as a rectangle (cantilever) or a trapezoid from base to top width (gravity).
        let stem_area = if cantilever {
            stem * h
        } else {
            ((base + stem) / 2.0) * h
        };
        let base_area = if cantilever { base * base_thk } else { 0.0 };
        let concrete_m3 = (stem_area + base_area) * l;
        let face_area_m2 = total_height * l;

        let ka = s.active_earth_coefficient_ka;
        let gamma = s.soil_unit_weight_kn_m3;
        let earth_thrust = 0.5 * ka * gamma * h * h + ka * p.surcharge_kpa * h;

        Derived {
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
            ultimate_thrust_kn_per_m: earth_thrust * s.load_factor_earth,
        }
    }
}

/// Indicative BOQ: five lines (spec 5.5), totals, and cost per m² of face.
pub fn boq(d: &Derived, s: &Standards) -> Result<Boq, BoqError> {
    let inputs = [
        BoqInput {
            item: "Excavation".into(),
            quantity: d.excavation_m3,
            unit: "m3",
            rate_key: "rate_excavation_nzd_per_m3",
        },
        BoqInput {
            item: format!("Concrete {}", s.concrete_label),
            quantity: d.concrete_m3,
            unit: "m3",
            rate_key: "rate_concrete_nzd_per_m3",
        },
        BoqInput {
            item: "Formwork".into(),
            quantity: d.formwork_m2,
            unit: "m2",
            rate_key: "rate_formwork_nzd_per_m2",
        },
        BoqInput {
            item: "Reinforcement".into(),
            quantity: d.rebar_t,
            unit: "t",
            rate_key: "rate_rebar_nzd_per_t",
        },
        BoqInput {
            item: "Subsoil drain".into(),
            quantity: d.drain_m,
            unit: "m",
            rate_key: "rate_drain_nzd_per_m",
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
        };
        derive_from_raw(raw, &std_()).unwrap().1
    }

    fn grav(h: f64, l: f64) -> Derived {
        let raw = RawParams {
            wall_type: Some("gravity".into()),
            height_m: Some(h),
            length_m: Some(l),
            surcharge_kpa: Some(0.0),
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
        assert!((boq.total - civil_boq::round2(sum)).abs() < 1e-9);
        assert!(boq.lines.iter().all(|l| l.cost.is_finite()));
        assert!(boq.cost_per_main_unit > 0.0);
        assert_eq!(boq.lines[1].item, "Concrete N32 (f'c = 32 MPa)");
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
        assert_eq!(s.unit_rate("rate_concrete_nzd_per_m3"), Some(450.0));
        assert_eq!(s.unit_rate("rate_unknown"), None);
    }
}
