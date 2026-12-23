//! Output writers and the golden-output harness (spec 6, 9).
//!
//! * `csv_table`: tables as CSV (csv crate).
//! * `pdf`: a plain text PDF writer (Helvetica, no embedded fonts, no dependency).
//! * `dxf`: a minimal DXF R2000 writer for closed polylines, units in metres.
//! * `xlsx`: a dependency-free XLSX writer (stored zip, inline strings).
//! * `golden`: compare an output with a committed reference JSON; regenerate only on request.

pub mod csv_table;
pub mod dxf;
pub mod golden;
pub mod json_diff;
pub mod pdf;
pub mod xlsx;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum OutputError {
    #[error("CSV write failed: {0}")]
    Csv(#[from] csv::Error),

    #[error("CSV output is not valid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
