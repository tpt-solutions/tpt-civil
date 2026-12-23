//! water-supply: concept-level water supply estimate (reference network; not a design tool). Runs the reference model.
//!
//!   water-supply --format text
//!   water-supply --format json --out water-supply.json --as-of 2026-12-23

use std::process::ExitCode;

use tpt_civil_cli::{json_bytes, main_with, read_text, reject_extra, write_output, Common};
use tpt_civil_water_supply::input_file;
use tpt_civil_water_supply::{boq_csv, build, standards_from, to_json, to_text, WaterInputs};

const USAGE: &str = "\
water-supply: concept-level water supply estimate (reference network; not a design tool)

USAGE:
  water-supply [--format text|json|csv] [--out FILE] [--standards FILE] [--as-of DATE]

  text (default) and json go to stdout unless --out is given. csv is the BOQ.";

fn run(common: &Common, rest: &[String]) -> Result<(), String> {
    reject_extra(rest)?;
    let set = standards_from(common.standards.as_deref()).map_err(|e| e.to_string())?;
    let inputs = match &common.input {
        Some(path) => input_file::from_toml_str(&read_text(path)?)?,
        None => WaterInputs::reference(),
    };
    let report = build(&inputs, &set, common.as_of()).map_err(|e| e.to_string())?;
    tpt_civil_cli::explain(common, &set);
    let bytes: Vec<u8> = match common.format_or("text") {
        "text" => to_text(&report).into_bytes(),
        "json" => json_bytes(&to_json(&report))?,
        "csv" => boq_csv(&report).map_err(|e| e.to_string())?.into_bytes(),
        other => return Err(format!("unknown format '{other}'; use text, json or csv")),
    };
    write_output(&bytes, common.out.as_deref())
}

fn main() -> ExitCode {
    main_with(USAGE, run)
}
