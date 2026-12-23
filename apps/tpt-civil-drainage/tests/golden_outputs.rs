//! Golden outputs for the reference stormwater network. Regenerate only with TPT_UPDATE_GOLDEN=1.

use std::path::PathBuf;

use tpt_civil_drainage::{boq_csv, build, reference_standards, to_json, DrainageInputs};
use tpt_civil_output::golden::assert_golden;
use tpt_civil_standards::Date;

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn report() -> tpt_civil_drainage::Report {
    build(
        &DrainageInputs::reference(),
        &reference_standards().unwrap(),
        Date::parse("2026-12-23").unwrap(),
    )
    .unwrap()
}

#[test]
fn reference_stormwater_json() {
    assert_golden(&golden("reference_stormwater.json"), &to_json(&report()));
}

#[test]
fn reference_stormwater_boq_csv() {
    let csv = boq_csv(&report()).unwrap();
    let path = golden("reference_stormwater_boq.csv");
    if std::env::var(tpt_civil_output::golden::UPDATE_ENV).as_deref() == Ok("1") {
        std::fs::write(&path, &csv).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "golden {} missing; create with TPT_UPDATE_GOLDEN=1",
            path.display()
        )
    });
    assert_eq!(csv, expected);
}
