//! Golden outputs for the reference 2 km road. Regenerate only with TPT_UPDATE_GOLDEN=1.

use std::path::PathBuf;

use tpt_civil_output::golden::assert_golden;
use tpt_civil_road::{boq_csv, build_report, reference_standards, to_json, RoadInputs};
use tpt_civil_standards::Date;

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name)
}

fn report() -> tpt_civil_road::RoadReport {
    let road = RoadInputs::reference_rural_2km().unwrap();
    build_report(
        &road,
        &reference_standards().unwrap(),
        Date::parse("2026-12-23").unwrap(),
    )
    .unwrap()
}

#[test]
fn reference_road_report_json() {
    assert_golden(&golden("reference_2km_road.json"), &to_json(&report()));
}

#[test]
fn reference_road_boq_csv() {
    let csv = boq_csv(&report()).unwrap();
    let path = golden("reference_2km_road_boq.csv");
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
