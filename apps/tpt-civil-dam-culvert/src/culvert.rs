//! Culvert sizing by headwater (concept level). Headwater is the larger of:
//!
//! - inlet control, a simplified weir/orifice model (not the HDS-5 form 2 equation): weir regime Q = Cw·D·H^1.5 when HW/D is at most the transition ratio,
//!   otherwise orifice regime HW = D/2 + (Q / (Cd·A))² / 2g;
//! - outlet control: HW = max(TW, D) − S·L + h_friction + (1 + ke)·V²/2g, with full-pipe
//!   friction h_f = L (Q n / (A R^(2/3)))².
//!
//! Both are approximations for a circular concrete barrel. Coefficients are project assumptions
//! (see the standards file). Partly full flow, submerged outlets and sediment are not modelled.

use std::f64::consts::PI;

use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;

pub const G: f64 = 9.81;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coeffs {
    pub orifice_cd: f64,
    pub weir_cw: f64,
    pub transition_hd: f64,
    pub entrance_ke: f64,
    pub manning_n: f64,
    pub max_velocity_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Input {
    pub flow_m3s: f64,
    pub length_m: f64,
    /// Barrel slope (fall per metre, positive downhill).
    pub slope: f64,
    /// Tailwater depth above the outlet invert, m.
    pub tailwater_m: f64,
    /// Largest acceptable headwater above the inlet invert, m.
    pub max_headwater_m: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Control {
    Inlet,
    Outlet,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CulvertDesign {
    pub diameter_m: f64,
    pub inlet_hw_m: f64,
    pub outlet_hw_m: f64,
    pub headwater_m: f64,
    pub control: Control,
    pub velocity_ms: f64,
}

pub fn check_input(i: &Input) -> Result<(), ValidationError> {
    check_range("flow_m3s", i.flow_m3s, 0.0, 1.0e4)?;
    check_range("length_m", i.length_m, 1.0, 5.0e3)?;
    check_range("slope", i.slope, 0.0, 1.0)?;
    check_range("tailwater_m", i.tailwater_m, 0.0, 100.0)?;
    check_range("max_headwater_m", i.max_headwater_m, 0.1, 100.0)?;
    Ok(())
}

fn area(d: f64) -> f64 {
    PI * d * d / 4.0
}

/// Inlet-control headwater above the inlet invert, m.
pub fn inlet_headwater_m(q: f64, d: f64, c: &Coeffs) -> f64 {
    let weir = (q / (c.weir_cw * d)).powf(2.0 / 3.0);
    if weir / d <= c.transition_hd {
        weir
    } else {
        let v = q / (c.orifice_cd * area(d));
        d / 2.0 + v * v / (2.0 * G)
    }
}

/// Outlet-control headwater above the inlet invert, m (full-pipe friction and entrance loss).
pub fn outlet_headwater_m(q: f64, d: f64, i: &Input, c: &Coeffs) -> f64 {
    let a = area(d);
    let r = d / 4.0;
    let v = q / a;
    let friction_slope = (q * c.manning_n / (a * r.powf(2.0 / 3.0))).powi(2);
    let friction = i.length_m * friction_slope;
    let entrance = (1.0 + c.entrance_ke) * v * v / (2.0 * G);
    let fall = i.slope * i.length_m;
    i.tailwater_m.max(d) - fall + friction + entrance
}

/// Smallest catalogue barrel (ascending, m) whose headwater is within the limit and whose barrel
/// velocity is within the maximum. `None` when no size qualifies.
pub fn size(i: &Input, c: &Coeffs, catalogue_m: &[f64]) -> Option<CulvertDesign> {
    for &d in catalogue_m {
        let velocity = i.flow_m3s / area(d);
        let inlet = inlet_headwater_m(i.flow_m3s, d, c);
        let outlet = outlet_headwater_m(i.flow_m3s, d, i, c);
        let hw = inlet.max(outlet);
        if hw <= i.max_headwater_m && velocity <= c.max_velocity_ms {
            let control = if outlet > inlet {
                Control::Outlet
            } else {
                Control::Inlet
            };
            return Some(CulvertDesign {
                diameter_m: d,
                inlet_hw_m: inlet,
                outlet_hw_m: outlet,
                headwater_m: hw,
                control,
                velocity_ms: velocity,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coeffs() -> Coeffs {
        Coeffs {
            orifice_cd: 0.6,
            weir_cw: 1.7,
            transition_hd: 1.2,
            entrance_ke: 0.5,
            manning_n: 0.013,
            max_velocity_ms: 6.0,
        }
    }

    #[test]
    fn inlet_orifice_regime_hand_calculated() {
        // D = 0.9 m, Q = 2.0 m³/s. Weir check: (2 / (1.7·0.9))^(2/3) = 1.192 m, HW/D = 1.32 > 1.2,
        // so orifice: A = 0.6362 m², v = 2/(0.6·0.6362) = 5.240 m/s,
        // HW = 0.45 + 5.240²/19.62 = 0.45 + 1.400 = 1.850 m.
        let hw = inlet_headwater_m(2.0, 0.9, &coeffs());
        assert!((hw - 1.850).abs() < 2e-3, "got {hw}");
    }

    #[test]
    fn inlet_weir_regime_for_small_flow() {
        // Q = 0.2 m³/s, D = 0.9: weir HW = (0.2/(1.7·0.9))^(2/3) = 0.4, HW/D = 0.44 < 1.2.
        let hw = inlet_headwater_m(0.2, 0.9, &coeffs());
        let expected = (0.2_f64 / (1.7 * 0.9)).powf(2.0 / 3.0);
        assert!((hw - expected).abs() < 1e-12);
        assert!(hw / 0.9 < 1.2);
    }

    #[test]
    fn outlet_control_hand_calculated() {
        // D = 0.9, Q = 2, L = 30, S = 0.01, TW = 0.5 (so max(TW, D) = 0.9).
        // A = 0.63617 m², R = 0.225 m, A R^(2/3) = 0.23533; Q n / that = 0.11049; squared 0.012208;
        // h_f = 30 · 0.012208 = 0.36616 m. V = 3.1438 m/s, 1.5 V²/2g = 0.75562 m.
        // fall = 0.3 m. HW_out = 0.9 − 0.3 + 0.36616 + 0.75562 = 1.72178 m (checked independently).
        let i = Input {
            flow_m3s: 2.0,
            length_m: 30.0,
            slope: 0.01,
            tailwater_m: 0.5,
            max_headwater_m: 2.0,
        };
        let hw = outlet_headwater_m(2.0, 0.9, &i, &coeffs());
        assert!((hw - 1.72178).abs() < 1e-4, "got {hw}");
    }

    #[test]
    fn sizing_picks_the_smallest_barrel_within_the_headwater_limit() {
        let i = Input {
            flow_m3s: 2.0,
            length_m: 30.0,
            slope: 0.01,
            tailwater_m: 0.5,
            max_headwater_m: 2.0,
        };
        let cat = [0.45, 0.6, 0.75, 0.9, 1.05, 1.2];
        let r = size(&i, &coeffs(), &cat).unwrap();
        assert_eq!(r.diameter_m, 0.9, "DN750 gives 3.28 m, DN900 gives 1.85 m");
        assert_eq!(r.control, Control::Inlet);
        assert!(r.headwater_m <= 2.0);
        // The next smaller size must fail.
        let smaller = size(&i, &coeffs(), &[0.75]);
        assert!(smaller.is_none());
    }

    #[test]
    fn rejects_out_of_range_input() {
        let bad = Input {
            flow_m3s: -1.0,
            length_m: 30.0,
            slope: 0.01,
            tailwater_m: 0.5,
            max_headwater_m: 2.0,
        };
        assert!(check_input(&bad).is_err());
    }
}
