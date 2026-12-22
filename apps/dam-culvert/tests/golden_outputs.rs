//! Golden outputs for the reference assets. Regenerate only with TPT_UPDATE_GOLDEN=1.

use std::path::PathBuf;

use civil_output::golden::assert_golden;
use civil_standards::Date;
use dam_culvert::{boq_csv, build, nz_dam_culvert_standards, to_json, AssetInputs};

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn report() -> dam_culvert::Report {
    build(
        &AssetInputs::reference(),
        &nz_dam_culvert_standards().unwrap(),
        Date::parse("2026-12-23").unwrap(),
    )
    .unwrap()
}

#[test]
fn reference_dam_culvert_json() {
    assert_golden(&golden("reference_dam_culvert.json"), &to_json(&report()));
}

#[test]
fn reference_dam_culvert_boq_csv() {
    let csv = boq_csv(&report()).unwrap();
    let path = golden("reference_dam_culvert_boq.csv");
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
