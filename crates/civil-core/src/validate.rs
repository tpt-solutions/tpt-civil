//! Validation helpers. The default is to reject; clamping is opt-in per field (spec 4.2).

use crate::ValidationError;

/// Accept `value` if it is finite and within `min..=max`; otherwise reject it.
pub fn check_range(
    field: &'static str,
    value: f64,
    min: f64,
    max: f64,
) -> Result<f64, ValidationError> {
    if !value.is_finite() {
        return Err(ValidationError::NotFinite { field, value });
    }
    if value < min || value > max {
        return Err(ValidationError::OutOfRange {
            field,
            value,
            min,
            max,
        });
    }
    Ok(value)
}

/// Opt-in clamping. Use only where a field documents that clamping is intended.
/// Non-finite input is still an error.
pub fn clamp_range(
    field: &'static str,
    value: f64,
    min: f64,
    max: f64,
) -> Result<f64, ValidationError> {
    if !value.is_finite() {
        return Err(ValidationError::NotFinite { field, value });
    }
    Ok(value.clamp(min, max))
}

/// Accept `value` only if it is one of `allowed`.
pub fn check_choice<'a>(
    field: &'static str,
    value: &str,
    allowed: &'a [&'a str],
) -> Result<&'a str, ValidationError> {
    allowed
        .iter()
        .copied()
        .find(|a| *a == value)
        .ok_or_else(|| ValidationError::InvalidChoice {
            field,
            value: value.to_string(),
            allowed: allowed.join(", "),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_out_of_range_instead_of_clamping() {
        let err = check_range("height_m", 99.0, 0.5, 12.0).unwrap_err();
        assert!(matches!(
            err,
            ValidationError::OutOfRange {
                field: "height_m",
                ..
            }
        ));
        assert!(err.to_string().contains("height_m"));
        assert!(check_range("height_m", -1.0, 0.5, 12.0).is_err());
    }

    #[test]
    fn accepts_both_bounds() {
        assert_eq!(check_range("x", 0.5, 0.5, 12.0), Ok(0.5));
        assert_eq!(check_range("x", 12.0, 0.5, 12.0), Ok(12.0));
    }

    #[test]
    fn rejects_non_finite() {
        assert!(matches!(
            check_range("x", f64::NAN, 0.0, 1.0),
            Err(ValidationError::NotFinite { .. })
        ));
        assert!(matches!(
            check_range("x", f64::INFINITY, 0.0, 1.0),
            Err(ValidationError::NotFinite { .. })
        ));
        assert!(clamp_range("x", f64::NAN, 0.0, 1.0).is_err());
    }

    #[test]
    fn clamp_is_explicit_and_bounded() {
        assert_eq!(clamp_range("x", 99.0, 0.0, 12.0), Ok(12.0));
        assert_eq!(clamp_range("x", -5.0, 1.0, 5000.0), Ok(1.0));
    }

    #[test]
    fn enum_values_must_match() {
        let allowed = ["cantilever", "gravity"];
        assert_eq!(
            check_choice("wall_type", "gravity", &allowed),
            Ok("gravity")
        );
        let err = check_choice("wall_type", "bored", &allowed).unwrap_err();
        assert!(matches!(err, ValidationError::InvalidChoice { .. }));
        assert!(err.to_string().contains("bored"));
    }
}
