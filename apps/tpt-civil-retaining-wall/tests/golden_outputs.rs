//! Golden-output tests for the reference wall (spec 9). Regenerate only with:
//!   TPT_UPDATE_GOLDEN=1 cargo test -p tpt-civil-retaining-wall
//! then review the diff of tests/golden/.

use std::path::PathBuf;

use tpt_civil_output::golden::assert_golden;
use tpt_civil_retaining_wall::report::{boq_csv, build_report, to_json};
use tpt_civil_retaining_wall::{reference_standards, RawParams};
use tpt_civil_standards::Date;

fn golden_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn reference_wall() -> RawParams {
    // Default cantilever: 3 m high, 30 m long, 10 kPa surcharge.
    RawParams::default()
}

#[test]
fn reference_cantilever_report_json() {
    let set = reference_standards().unwrap();
    let report = build_report(reference_wall(), &set, Date::parse("2026-12-23").unwrap()).unwrap();
    assert_golden(&golden_path("cantilever_default.json"), &to_json(&report));
}

#[test]
fn reference_cantilever_boq_csv() {
    let set = reference_standards().unwrap();
    let report = build_report(reference_wall(), &set, Date::parse("2026-12-23").unwrap()).unwrap();
    let csv = boq_csv(&report).unwrap();
    let path = golden_path("cantilever_default_boq.csv");
    if std::env::var(tpt_civil_output::golden::UPDATE_ENV).as_deref() == Ok("1") {
        std::fs::write(&path, &csv).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "golden file {} is missing; create it with TPT_UPDATE_GOLDEN=1",
            path.display()
        )
    });
    assert_eq!(csv, expected, "BOQ CSV differs from golden file");
}
