//! tunnel: concept-level tunnel estimate. Runs the reference tunnel.
//!
//!   tunnel --format text
//!   tunnel --format json --out tunnel.json --ground ground.csv --as-of 2026-12-23

use std::path::PathBuf;
use std::process::ExitCode;

use tpt_civil_cli::{
    design_basis, json_bytes, json_with_basis, main_with, read_text, require_out_for_pdf,
    text_with_basis, write_output, Common,
};
use tpt_civil_linear::GroundProfile;
use tpt_civil_output::pdf::text_report_pdf;
use tpt_civil_tunnel::{boq_csv, build, standards_from, to_json, to_text, TunnelInputs};

const USAGE: &str = "\
tunnel: concept-level tunnel estimate (reference alignment; not a design tool)

USAGE:
  tunnel [--format text|json|csv|pdf] [--out FILE] [--standards FILE] [--as-of DATE]
         [--ground CSV | --survey XYZ_CSV]

  --ground: chainage_m,elevation_m rows of existing ground along the tunnel.
  --survey: x_m,y_m,z_m rows in order along the line; chainage is the distance along it.

  text (default) and json go to stdout unless --out is given. csv is the BOQ. pdf is a binary file: give --out FILE.";

/// The tunnel's own flags: `--ground FILE` or `--survey FILE`.
fn ground_flags(rest: &[String]) -> Result<(Option<PathBuf>, Option<PathBuf>), String> {
    let mut ground = None;
    let mut survey = None;
    let mut i = 0;
    while i < rest.len() {
        let (flag, inline) = match rest[i].split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (rest[i].as_str(), None),
        };
        let mut step = 1;
        let value = match inline {
            Some(v) => v,
            None => {
                step = 2;
                rest.get(i + 1)
                    .cloned()
                    .ok_or_else(|| format!("{flag} needs a value"))?
            }
        };
        match flag {
            "--ground" => ground = Some(PathBuf::from(value)),
            "--survey" => survey = Some(PathBuf::from(value)),
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += step;
    }
    Ok((ground, survey))
}

fn run(common: &Common, rest: &[String]) -> Result<(), String> {
    let (ground, survey) = ground_flags(rest)?;
    let set = standards_from(common.standards.as_deref()).map_err(|e| e.to_string())?;
    let mut inputs = match &common.input {
        Some(path) => tpt_civil_tunnel::input_file::from_toml_str(&read_text(path)?)?,
        None => TunnelInputs::reference().map_err(|e| e.to_string())?,
    };
    if let Some(path) = survey.as_ref().or(ground.as_ref()) {
        let text = read_text(path)?;
        let points = if survey.is_some() {
            tpt_civil_gis::survey_to_chainage_profile(&text).map_err(|e| e.to_string())?
        } else {
            tpt_civil_gis::read_chainage_profile(&text).map_err(|e| e.to_string())?
        };
        inputs.ground = GroundProfile::new(&points).map_err(|e| e.to_string())?;
    }
    let report = build(&inputs, &set, common.as_of()).map_err(|e| e.to_string())?;
    tpt_civil_cli::explain(common, &set, &report.formulas);
    require_out_for_pdf(common)?;
    let basis = design_basis("tunnel", common, tpt_civil_tunnel::REFERENCE_NZ_TOML)?;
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
