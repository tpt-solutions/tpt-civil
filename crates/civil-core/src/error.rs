use thiserror::Error;

/// Typed validation error. Names the field and, where it applies, the allowed range.
///
/// Out-of-range and non-finite values are errors, never silent coercions (spec P2).
#[derive(Debug, Clone, PartialEq, Error)]
pub enum ValidationError {
    #[error("{field} = {value} is outside the allowed range {min} to {max}")]
    OutOfRange {
        field: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },

    #[error("{field} must be a finite number; got {value}")]
    NotFinite { field: &'static str, value: f64 },

    #[error("{field} must be one of {allowed}; got '{value}'")]
    InvalidChoice {
        field: &'static str,
        value: String,
        allowed: String,
    },

    #[error("expected {expected} objective values per point; got {found}")]
    ObjectiveCount { expected: usize, found: usize },
}
