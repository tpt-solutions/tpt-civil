//! Shared core for every tpt-civil asset: the `AssetModel` trait, typed validation
//! errors and validation helpers, and the Pareto front for option comparison.
//!
//! Concept-level only. Nothing here is a design check.

pub mod error;
pub mod pareto;
pub mod validate;

pub use error::ValidationError;

/// A parametric civil asset (spec 4.2).
///
/// * `validate` turns raw input into a checked `Params` value, or a typed error.
/// * `derive` is a pure function of parameters and standards. No I/O, no global state.
///
/// An update creates a new `Params` value and calls `derive` again; results are never
/// mutated in place.
pub trait AssetModel {
    /// Unvalidated user input (fields may be missing).
    type Raw;
    /// Validated parameters.
    type Params;
    /// Standards values used by this domain.
    type Standards;
    /// Derived quantities.
    type Derived;

    fn validate(raw: Self::Raw) -> Result<Self::Params, ValidationError>;

    fn derive(params: &Self::Params, standards: &Self::Standards) -> Self::Derived;
}
