//! Linear works (spec Phase 2): horizontal alignment, vertical profile, cross-section templates,
//! and earthworks quantities per chainage interval. Concept level; not a design check.

pub mod horizontal;
pub mod input;
pub mod quantities;
pub mod section;
pub mod vertical;

pub use horizontal::{Alignment, Element, Point};
pub use quantities::{earthworks, GroundProfile, IntervalQuantity, Quantities};
pub use section::{SectionTemplate, TemplateSchedule};
pub use tpt_civil_core::ValidationError;
pub use vertical::{Pvi, VerticalProfile};

use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum LinearError {
    #[error(transparent)]
    Validation(#[from] ValidationError),

    #[error("{0}")]
    Geometry(String),

    #[error("{what} = {value} is outside {min} to {max}")]
    OutOfRange {
        what: &'static str,
        value: f64,
        min: f64,
        max: f64,
    },
}
