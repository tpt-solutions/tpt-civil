//! Golden outputs for the reference 3-span beam bridge. Regenerate only with TPT_UPDATE_GOLDEN=1.

use std::path::PathBuf;

use tpt_civil_bridge::{boq_csv, build, reference_standards, to_json, BridgeInputs};
use tpt_civil_output::golden::assert_golden;
use tpt_civil_standards::Date;

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn model() -> tpt_civil_bridge::Model {
    build(
        &BridgeInputs::reference_three_span_beam(),
        &reference_standards().unwrap(),
        Date::parse("2026-12-23").unwrap(),
    )
    .unwrap()
}

#[test]
fn reference_beam_bridge_json() {
    assert_golden(&golden("reference_3span_beam.json"), &to_json(&model()));
}

#[test]
fn reference_beam_bridge_boq_csv() {
    let csv = boq_csv(&model()).unwrap();
    let path = golden("reference_3span_beam_boq.csv");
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
