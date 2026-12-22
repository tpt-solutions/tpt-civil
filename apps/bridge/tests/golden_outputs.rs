//! Golden outputs for the reference 3-span beam bridge. Regenerate only with TPT_UPDATE_GOLDEN=1.

use std::path::PathBuf;

use bridge::{boq_csv, build, nz_bridge_standards, to_json, BridgeInputs};
use civil_output::golden::assert_golden;
use civil_standards::Date;

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn model() -> bridge::Model {
    build(
        &BridgeInputs::reference_three_span_beam(),
        &nz_bridge_standards().unwrap(),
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
    if std::env::var(civil_output::golden::UPDATE_ENV).as_deref() == Ok("1") {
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
