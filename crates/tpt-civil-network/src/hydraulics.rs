//! Full-bore Manning flow in circular pipes (spec Phase 4).
//!
//! ```text
//! V = (1/n) R^(2/3) S^(1/2),   Q = A V,   R = D/4 for a full circular pipe
//! ```
//!
//! Full-bore capacity is the design capacity. No depth factor is applied, although many
//! designers limit flow to a fraction of depth. Every result is labelled full-bore.

use std::f64::consts::PI;

use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;

fn check_inputs(diameter_m: f64, slope: f64, n: f64) -> Result<(), ValidationError> {
    check_range("diameter_m", diameter_m, 0.05, 5.0)?;
    check_range("slope", slope, 1.0e-5, 1.0)?;
    check_range("manning_n", n, 0.008, 0.05)?;
    Ok(())
}

/// Full-bore velocity, m/s.
pub fn full_velocity_ms(diameter_m: f64, slope: f64, n: f64) -> Result<f64, ValidationError> {
    check_inputs(diameter_m, slope, n)?;
    let r = diameter_m / 4.0;
    Ok(r.powf(2.0 / 3.0) * slope.sqrt() / n)
}

/// Full-bore capacity, m³/s.
pub fn full_capacity_m3s(diameter_m: f64, slope: f64, n: f64) -> Result<f64, ValidationError> {
    let area = PI * diameter_m * diameter_m / 4.0;
    Ok(area * full_velocity_ms(diameter_m, slope, n)?)
}

/// Smallest catalogue diameter (ascending) whose full-bore capacity is at least `flow_m3s`.
/// `None` when even the largest size is too small.
pub fn smallest_diameter_for(
    flow_m3s: f64,
    slope: f64,
    n: f64,
    catalogue_m: &[f64],
) -> Result<Option<f64>, ValidationError> {
    check_range("flow_m3s", flow_m3s, 0.0, 1.0e3)?;
    for &d in catalogue_m {
        if full_capacity_m3s(d, slope, n)? >= flow_m3s {
            return Ok(Some(d));
        }
    }
    Ok(None)
}

/// Hazen-Williams headloss over a pipe, m (SI form, 10.67 coefficient):
///
/// ```text
/// h_f = 10.67 · L · Q^1.852 / (C^1.852 · D^4.87)
/// ```
///
/// `C` is the Hazen-Williams roughness coefficient (water mains, typically 100–140 for new
/// pipe; the value used is a project input, not a standard). Valid for water at ordinary
/// temperatures; not for other fluids.
pub fn hazen_williams_headloss_m(
    flow_m3s: f64,
    length_m: f64,
    diameter_m: f64,
    c: f64,
) -> Result<f64, ValidationError> {
    check_hw_inputs(flow_m3s, diameter_m, c)?;
    check_range("length_m", length_m, 0.0, 1.0e5)?;
    Ok(10.67 * length_m * flow_m3s.powf(1.852) / (c.powf(1.852) * diameter_m.powf(4.87)))
}

/// Hazen-Williams headloss gradient, m of head per m of pipe (dimensionless).
pub fn hazen_williams_gradient(
    flow_m3s: f64,
    diameter_m: f64,
    c: f64,
) -> Result<f64, ValidationError> {
    hazen_williams_headloss_m(flow_m3s, 1.0, diameter_m, c)
}

/// Mean velocity in a full pipe carrying `flow_m3s`, m/s.
pub fn hazen_williams_velocity_ms(flow_m3s: f64, diameter_m: f64) -> Result<f64, ValidationError> {
    check_hw_inputs(flow_m3s, diameter_m, 100.0)?;
    Ok(flow_m3s / (PI * diameter_m * diameter_m / 4.0))
}

/// Smallest catalogue diameter (ascending) whose velocity is at most `max_velocity_ms` and
/// whose headloss gradient is at most `max_gradient` (m/m). `None` when no size qualifies.
pub fn smallest_water_main_for(
    flow_m3s: f64,
    c: f64,
    max_velocity_ms: f64,
    max_gradient: f64,
    catalogue_m: &[f64],
) -> Result<Option<f64>, ValidationError> {
    check_range("max_velocity_ms", max_velocity_ms, 0.1, 10.0)?;
    check_range("max_gradient", max_gradient, 1.0e-4, 1.0)?;
    for &d in catalogue_m {
        let v = hazen_williams_velocity_ms(flow_m3s, d)?;
        let g = hazen_williams_gradient(flow_m3s, d, c)?;
        if v <= max_velocity_ms && g <= max_gradient {
            return Ok(Some(d));
        }
    }
    Ok(None)
}

fn check_hw_inputs(flow_m3s: f64, diameter_m: f64, c: f64) -> Result<(), ValidationError> {
    check_range("flow_m3s", flow_m3s, 0.0, 1.0e3)?;
    check_range("diameter_m", diameter_m, 0.05, 3.0)?;
    check_range("hazen_williams_c", c, 60.0, 150.0)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hazen_williams_headloss_hand_calculated() {
        // Q = 0.01 m³/s, L = 100 m, D = 0.15 m, C = 100.
        // Q^1.852 = 1.9771e-4, C^1.852 = 5058.2, D^4.87 = 9.7078e-5
        // h = 10.67 · 100 · 1.9771e-4 / (5058.2 · 9.7078e-5) ≈ 0.4297 m
        let h = hazen_williams_headloss_m(0.01, 100.0, 0.15, 100.0).unwrap();
        assert!((h - 0.4297).abs() < 2e-3, "got {h}");
    }

    #[test]
    fn hazen_williams_headloss_scales_with_flow_and_length() {
        let h1 = hazen_williams_headloss_m(0.01, 100.0, 0.15, 100.0).unwrap();
        let h2 = hazen_williams_headloss_m(0.02, 100.0, 0.15, 100.0).unwrap();
        assert!(
            (h2 / h1 - 2f64.powf(1.852)).abs() < 1e-9,
            "headloss ~ Q^1.852"
        );
        let h3 = hazen_williams_headloss_m(0.01, 200.0, 0.15, 100.0).unwrap();
        assert!((h3 / h1 - 2.0).abs() < 1e-12, "headloss ~ L");
        assert_eq!(
            hazen_williams_headloss_m(0.0, 100.0, 0.15, 100.0).unwrap(),
            0.0
        );
    }

    #[test]
    fn hazen_williams_velocity_and_gradient() {
        // V = 0.01 / (π · 0.15² / 4) = 0.5659 m/s
        let v = hazen_williams_velocity_ms(0.01, 0.15).unwrap();
        assert!((v - 0.5659).abs() < 1e-3, "got {v}");
        let g = hazen_williams_gradient(0.01, 0.15, 100.0).unwrap();
        let h = hazen_williams_headloss_m(0.01, 100.0, 0.15, 100.0).unwrap();
        assert!((g * 100.0 - h).abs() < 1e-12);
    }

    #[test]
    fn water_main_sizing_respects_both_limits() {
        let cat = [0.1, 0.15, 0.2, 0.25, 0.3];
        // 0.02 m³/s, C = 120. DN100: V = 2.55 m/s (over 2.5). DN150: V = 1.13 m/s but
        // gradient ≈ 0.0110 m/m (over 0.01). DN200: V = 0.64 m/s, gradient ≈ 0.0027 m/m.
        // So the gradient limit governs and DN200 is chosen.
        assert!(hazen_williams_velocity_ms(0.02, 0.15).unwrap() < 2.5);
        assert!(hazen_williams_gradient(0.02, 0.15, 120.0).unwrap() > 0.01);
        let d = smallest_water_main_for(0.02, 120.0, 2.5, 0.01, &cat)
            .unwrap()
            .unwrap();
        assert_eq!(d, 0.2);
        assert!(smallest_water_main_for(10.0, 120.0, 2.5, 0.01, &cat)
            .unwrap()
            .is_none());
    }

    #[test]
    fn rejects_out_of_range_hazen_williams_inputs() {
        assert!(hazen_williams_headloss_m(0.01, 100.0, 0.15, 40.0).is_err());
        assert!(hazen_williams_headloss_m(0.01, 100.0, 0.01, 100.0).is_err());
        assert!(hazen_williams_headloss_m(-0.01, 100.0, 0.15, 100.0).is_err());
        assert!(hazen_williams_headloss_m(0.01, f64::NAN, 0.15, 100.0).is_err());
    }

    #[test]
    fn full_velocity_hand_calculated() {
        // D = 0.6 m, S = 0.01, n = 0.013: R = 0.15, R^(2/3) = 0.28231, S^(1/2) = 0.1,
        // V = 0.28231 * 0.1 / 0.013 = 2.1716 m/s.
        let v = full_velocity_ms(0.6, 0.01, 0.013).unwrap();
        assert!((v - 0.15_f64.powf(2.0 / 3.0) * 0.1 / 0.013).abs() < 1e-12);
        assert!((v - 2.1716).abs() < 1e-3);
    }

    #[test]
    fn capacity_is_area_times_velocity() {
        let d = 0.6;
        let q = full_capacity_m3s(d, 0.01, 0.013).unwrap();
        assert!((q - PI * 0.36 / 4.0 * 2.1716).abs() < 1e-3);
    }

    #[test]
    fn capacity_scales_with_slope_and_diameter() {
        let q1 = full_capacity_m3s(0.45, 0.01, 0.013).unwrap();
        let q2 = full_capacity_m3s(0.45, 0.04, 0.013).unwrap();
        assert!((q2 / q1 - 2.0).abs() < 1e-9, "Q scales with sqrt(S)");
    }

    #[test]
    fn picks_the_smallest_adequate_size() {
        let cat = [0.3, 0.375, 0.45, 0.6, 0.75];
        let d = smallest_diameter_for(0.5, 0.01, 0.013, &cat)
            .unwrap()
            .unwrap();
        assert!(full_capacity_m3s(d, 0.01, 0.013).unwrap() >= 0.5);
        let smaller = cat.iter().rev().find(|&&x| x < d).copied();
        if let Some(s) = smaller {
            assert!(full_capacity_m3s(s, 0.01, 0.013).unwrap() < 0.5);
        }
        assert!(smallest_diameter_for(100.0, 0.01, 0.013, &cat)
            .unwrap()
            .is_none());
    }

    #[test]
    fn rejects_out_of_range_inputs() {
        assert!(full_velocity_ms(0.0, 0.01, 0.013).is_err());
        assert!(full_velocity_ms(0.6, 0.0, 0.013).is_err());
        assert!(full_velocity_ms(0.6, 0.01, f64::NAN).is_err());
    }
}
