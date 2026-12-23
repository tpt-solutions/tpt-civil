//! Golden comparison with the JavaScript prototype over an input grid (spec 5.9).
//! The reference file was generated from the prototype before its deletion; see the file's
//! `generated_by` field. The Rust port must reproduce every number.

use serde_json::Value;
use tpt_civil_retaining_wall::report::build_report;
use tpt_civil_retaining_wall::RawParams;
use tpt_civil_standards::Date;

const GRID: &str = include_str!("golden/js_prototype_grid.json");

fn close(name: &str, expected: f64, actual: f64, failures: &mut Vec<String>) {
    let tol = 1e-9 * expected.abs().max(1.0);
    if (expected - actual).abs() > tol {
        failures.push(format!("{name}: prototype {expected}, rust {actual}"));
    }
}

#[test]
fn rust_port_matches_javascript_prototype_on_grid() {
    let grid: Value = serde_json::from_str(GRID).expect("grid file parses");
    let cases = grid["cases"].as_array().expect("cases array");
    assert_eq!(cases.len(), 400);

    let set = tpt_civil_standards::StandardsSet::from_toml_str(
        tpt_civil_retaining_wall::REFERENCE_NZ_TOML,
    )
    .unwrap();
    let today = Date::parse("2026-12-23").unwrap();
    let mut failures = Vec::new();

    for (idx, case) in cases.iter().enumerate() {
        let input = &case["input"];
        let raw = RawParams {
            wall_type: input["wall_type"].as_str().map(String::from),
            height_m: input["height_m"].as_f64(),
            length_m: input["length_m"].as_f64(),
            surcharge_kpa: input["surcharge_kpa"].as_f64(),
            backfill_slope_deg: None,
            water_table_depth_m: None,
            batter_m: None,
        };
        let report = build_report(raw, &set, today).expect("grid inputs are in range");
        let label = format!("case {idx} {input}");

        let d = &case["derived"];
        let r = &report.derived;
        close(
            &format!("{label} stem"),
            d["stem_thickness_m"].as_f64().unwrap(),
            r.stem_thickness_m,
            &mut failures,
        );
        close(
            &format!("{label} base"),
            d["base_width_m"].as_f64().unwrap(),
            r.base_width_m,
            &mut failures,
        );
        close(
            &format!("{label} base_thk"),
            d["base_thickness_m"].as_f64().unwrap(),
            r.base_thickness_m,
            &mut failures,
        );
        close(
            &format!("{label} total_h"),
            d["total_height_m"].as_f64().unwrap(),
            r.total_height_m,
            &mut failures,
        );
        close(
            &format!("{label} face"),
            d["face_area_m2"].as_f64().unwrap(),
            r.face_area_m2,
            &mut failures,
        );
        close(
            &format!("{label} concrete"),
            d["concrete_m3"].as_f64().unwrap(),
            r.concrete_m3,
            &mut failures,
        );
        close(
            &format!("{label} rebar"),
            d["rebar_t"].as_f64().unwrap(),
            r.rebar_t,
            &mut failures,
        );
        close(
            &format!("{label} formwork"),
            d["formwork_m2"].as_f64().unwrap(),
            r.formwork_m2,
            &mut failures,
        );
        close(
            &format!("{label} excavation"),
            d["excavation_m3"].as_f64().unwrap(),
            r.excavation_m3,
            &mut failures,
        );
        close(
            &format!("{label} drain"),
            d["drain_m"].as_f64().unwrap(),
            r.drain_m,
            &mut failures,
        );
        close(
            &format!("{label} thrust"),
            d["earth_thrust_kn_per_m"].as_f64().unwrap(),
            r.earth_thrust_kn_per_m,
            &mut failures,
        );
        close(
            &format!("{label} ult"),
            d["ultimate_thrust_kn_per_m"].as_f64().unwrap(),
            r.ultimate_thrust_kn_per_m,
            &mut failures,
        );

        let b = &case["boq"];
        let lines = b["lines"].as_array().unwrap();
        assert_eq!(lines.len(), report.boq.lines.len());
        for (i, (exp, act)) in lines.iter().zip(&report.boq.lines).enumerate() {
            assert_eq!(
                exp["item"].as_str().unwrap(),
                act.item,
                "{label} line {i} item"
            );
            close(
                &format!("{label} line {i} qty"),
                exp["quantity"].as_f64().unwrap(),
                act.quantity,
                &mut failures,
            );
            close(
                &format!("{label} line {i} rate"),
                exp["rate_nzd"].as_f64().unwrap(),
                act.rate,
                &mut failures,
            );
            close(
                &format!("{label} line {i} cost"),
                exp["cost_nzd"].as_f64().unwrap(),
                act.cost,
                &mut failures,
            );
        }
        close(
            &format!("{label} total"),
            b["total_nzd"].as_f64().unwrap(),
            report.boq.total,
            &mut failures,
        );
        close(
            &format!("{label} cost/m2"),
            b["cost_per_m2_face_nzd"].as_f64().unwrap(),
            report.boq.cost_per_main_unit,
            &mut failures,
        );
    }

    assert!(
        failures.is_empty(),
        "{} values differ from the prototype; first few:\n{}",
        failures.len(),
        failures
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}
