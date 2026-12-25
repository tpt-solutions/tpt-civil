//! Sharp-crested weir by the Francis formula, metric form, with end contractions:
//!
//! ```text
//! Q = C (L - 0.1 · n · H) · H^1.5      C = 1.84, n = contracted ends (0, 1 or 2)
//! ```
//!
//! Valid for free flow over a sharp crest with head well below the crest length. No submergence,
//! approach velocity or nappe effects are modelled.

use tpt_civil_core::validate::check_range;
use tpt_civil_core::ValidationError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Input {
    pub flow_m3s: f64,
    /// Design head over the crest, m.
    pub design_head_m: f64,
    /// Contracted ends, 0, 1 or 2.
    pub contractions: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Design {
    /// Crest length needed to pass the flow at the design head, m (not rounded).
    pub length_exact_m: f64,
    /// Crest length rounded up to 0.5 m, m.
    pub length_m: f64,
    pub design_head_m: f64,
}

pub fn check_input(i: &Input) -> Result<(), ValidationError> {
    check_range("flow_m3s", i.flow_m3s, 0.0, 1.0e4)?;
    check_range("design_head_m", i.design_head_m, 0.05, 10.0)?;
    if i.contractions > 2 {
        return Err(ValidationError::InvalidChoice {
            field: "contractions",
            value: i.contractions.to_string(),
            allowed: "0, 1 or 2".into(),
        });
    }
    Ok(())
}

/// Discharge over a crest of length `length_m` at head `head_m`, m³/s.
pub fn capacity_m3s(length_m: f64, head_m: f64, contractions: u8, coeff: f64) -> f64 {
    let n = f64::from(contractions);
    coeff * (length_m - 0.1 * n * head_m) * head_m.powf(1.5)
}

/// Crest length passing `flow_m3s` at `head_m`, m.
pub fn required_length_m(flow_m3s: f64, head_m: f64, contractions: u8, coeff: f64) -> f64 {
    let n = f64::from(contractions);
    flow_m3s / (coeff * head_m.powf(1.5)) + 0.1 * n * head_m
}

/// Head over a crest of length `length_m` passing `flow_m3s`, m. Found by bisection on the
/// monotone part of the Francis curve (the increasing branch, H < 6L/n when contracted).
pub fn head_for_flow_m(flow_m3s: f64, length_m: f64, contractions: u8, coeff: f64) -> f64 {
    let n = f64::from(contractions);
    let mut lo = 0.0;
    let mut hi = if n > 0.0 {
        (6.0 * length_m / n).min(50.0)
    } else {
        50.0
    };
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if capacity_m3s(length_m, mid, contractions, coeff) < flow_m3s {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

pub fn design(i: &Input, coeff: f64) -> Result<Design, ValidationError> {
    check_input(i)?;
    let exact = required_length_m(i.flow_m3s, i.design_head_m, i.contractions, coeff);
    Ok(Design {
        length_exact_m: exact,
        length_m: (exact * 2.0).ceil() / 2.0,
        design_head_m: i.design_head_m,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: f64 = 1.84;

    #[test]
    fn required_length_hand_calculated() {
        // Q = 50, H = 1.5, n = 2: H^1.5 = 1.8371, C·H^1.5 = 3.3802, 50 / 3.3802 = 14.791,
        // plus 0.1·2·1.5 = 0.3, so L = 15.091 m.
        let l = required_length_m(50.0, 1.5, 2, C);
        assert!((l - 15.091).abs() < 1e-3, "got {l}");
        assert!((capacity_m3s(l, 1.5, 2, C) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn design_rounds_length_up_to_half_metre() {
        let d = design(
            &Input {
                flow_m3s: 50.0,
                design_head_m: 1.5,
                contractions: 2,
            },
            C,
        )
        .unwrap();
        assert_eq!(d.length_m, 15.5);
        assert!(d.length_m >= d.length_exact_m);
    }

    #[test]
    fn head_inverts_capacity() {
        let h = head_for_flow_m(120.0, 40.0, 2, C);
        assert!((capacity_m3s(40.0, h, 2, C) - 120.0).abs() < 1e-6);
        // Contraction-free weir of the same length carries more at the same head.
        assert!(capacity_m3s(40.0, h, 0, C) > 120.0);
    }

    #[test]
    fn rejects_more_than_two_contractions() {
        let bad = Input {
            flow_m3s: 1.0,
            design_head_m: 1.0,
            contractions: 3,
        };
        assert!(check_input(&bad).is_err());
    }
}
