//! road: concept-level rural road estimate. Runs the reference 2 km road.
//!
//!   road --format text
//!   road --format json --out road.json --as-of 2026-12-23

use std::process::ExitCode;

use tpt_civil_cli::{
    design_basis, json_bytes, json_with_basis, main_with, read_text, reject_extra,
    require_out_for_pdf, text_with_basis, write_output, Common,
};
use tpt_civil_output::pdf::text_report_pdf;
use tpt_civil_road::{boq_csv, build_report, standards_from, to_json, to_text, RoadInputs};

const USAGE: &str = "\
road: concept-level rural road estimate (reference 2 km road; not a design tool)

USAGE:
  road [--format text|json|csv|pdf] [--out FILE] [--standards FILE] [--as-of DATE]

  text (default) and json go to stdout unless --out is given. csv is the BOQ. pdf is a binary file: give --out FILE.";

fn run(common: &Common, rest: &[String]) -> Result<(), String> {
    reject_extra(rest)?;
    let road = match &common.input {
        Some(path) => tpt_civil_road::input_file::from_toml_str(&read_text(path)?)?,
        None => RoadInputs::reference_rural_2km().map_err(|e| e.to_string())?,
    };
    let standards = standards_from(common.standards.as_deref()).map_err(|e| e.to_string())?;
    let report = build_report(&road, &standards, common.as_of()).map_err(|e| e.to_string())?;
    tpt_civil_cli::explain(common, &standards, &report.derived.formulas);
    require_out_for_pdf(common)?;
    let basis = design_basis("road", common, tpt_civil_road::REFERENCE_NZ_TOML)?;
    let bytes: Vec<u8> = match common.format_or("text") {
        "text" => text_with_basis(to_text(&report), &basis).into_bytes(),
        "json" => json_bytes(&json_with_basis(to_json(&report), &basis))?,
        "pdf" => text_report_pdf(&text_with_basis(to_text(&report), &basis)),
        "csv" => boq_csv(&report).map_err(|e| e.to_string())?.into_bytes(),
        other => return Err(format!("unknown format '{other}'; use text, json or csv")),
    };
    write_output(&bytes, common.out.as_deref())
}

fn main() -> ExitCode {
    main_with(USAGE, run)
}
