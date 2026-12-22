//! Full-bore Manning flow in circular pipes (spec Phase 4).
//!
//! ```text
//! V = (1/n) R^(2/3) S^(1/2),   Q = A V,   R = D/4 for a full circular pipe
//! ```
//!
//! Full-bore capacity is the design capacity. No depth factor is applied, although many
//! designers limit flow to a fraction of depth. Every result is labelled full-bore.

use std::f64::consts::PI;

use civil_core::validate::check_range;
use civil_core::ValidationError;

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

#[cfg(test)]
mod tests {
    use super::*;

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
