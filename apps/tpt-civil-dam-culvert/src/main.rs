//! dam-culvert: concept-level culvert, weir and dam estimate (reference assets; not a design tool). Runs the reference model.
//!
//!   dam-culvert --format text
//!   dam-culvert --format json --out dam-culvert.json --as-of 2026-12-23

use std::process::ExitCode;

use tpt_civil_cli::{
    design_basis, json_bytes, json_with_basis, main_with, read_text, reject_extra,
    require_out_for_pdf, text_with_basis, write_output, Common,
};
use tpt_civil_dam_culvert::input_file;
use tpt_civil_dam_culvert::{boq_csv, build, standards_from, to_json, to_text, AssetInputs};
use tpt_civil_output::pdf::text_report_pdf;

const USAGE: &str = "\
dam-culvert: concept-level culvert, weir and dam estimate (reference assets; not a design tool)

USAGE:
  dam-culvert [--format text|json|csv|pdf] [--out FILE] [--standards FILE] [--as-of DATE]

  text (default) and json go to stdout unless --out is given. csv is the BOQ. pdf is a binary file: give --out FILE.";

fn run(common: &Common, rest: &[String]) -> Result<(), String> {
    reject_extra(rest)?;
    let set = standards_from(common.standards.as_deref()).map_err(|e| e.to_string())?;
    let inputs = match &common.input {
        Some(path) => input_file::from_toml_str(&read_text(path)?)?,
        None => AssetInputs::reference(),
    };
    let report = build(&inputs, &set, common.as_of()).map_err(|e| e.to_string())?;
    tpt_civil_cli::explain(common, &set, &report.design.formulas);
    require_out_for_pdf(common)?;
    let basis = design_basis(
        "dam-culvert",
        common,
        tpt_civil_dam_culvert::REFERENCE_NZ_TOML,
    )?;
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
