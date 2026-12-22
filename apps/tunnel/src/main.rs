//! tunnel: concept-level tunnel estimate. Runs the reference tunnel.
//!
//!   tunnel --format text
//!   tunnel --format json --out water.json

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use civil_linear::GroundProfile;
use civil_standards::Date;
use tunnel::{boq_csv, build, standards_from, to_json, to_text, TunnelInputs};

const USAGE: &str = "\
tunnel: concept-level tunnel estimate (reference alignment; not a design tool)

USAGE:
  tunnel [--format text|json|csv] [--out FILE] [--standards FILE]
         [--ground CSV | --survey XYZ_CSV]

  --ground: chainage_m,elevation_m rows of existing ground along the tunnel.
  --survey: x_m,y_m,z_m rows in order along the line; chainage is the distance along it.

  text (default) and json go to stdout unless --out is given. csv is the BOQ.
  -h, --help  show this help";

fn run(args: &[String]) -> Result<(), String> {
    let mut format = "text".to_string();
    let mut out: Option<PathBuf> = None;
    let mut standards: Option<PathBuf> = None;
    let mut ground: Option<PathBuf> = None;
    let mut survey: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--format" => {
                i += 1;
                format = args.get(i).cloned().ok_or("--format needs a value")?;
            }
            "--out" => {
                i += 1;
                out = Some(PathBuf::from(args.get(i).ok_or("--out needs a value")?));
            }
            "--standards" => {
                i += 1;
                standards = Some(PathBuf::from(
                    args.get(i).ok_or("--standards needs a value")?,
                ));
            }
            "--ground" => {
                i += 1;
                ground = Some(PathBuf::from(args.get(i).ok_or("--ground needs a value")?));
            }
            "--survey" => {
                i += 1;
                survey = Some(PathBuf::from(args.get(i).ok_or("--survey needs a value")?));
            }
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += 1;
    }
    let set = standards_from(standards.as_deref()).map_err(|e| e.to_string())?;
    let mut inputs = TunnelInputs::reference().map_err(|e| e.to_string())?;
    if let Some(path) = survey.as_ref().or(ground.as_ref()) {
        let text =
            fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let points = if survey.is_some() {
            civil_gis::survey_to_chainage_profile(&text).map_err(|e| e.to_string())?
        } else {
            civil_gis::read_chainage_profile(&text).map_err(|e| e.to_string())?
        };
        inputs.ground = GroundProfile::new(&points).map_err(|e| e.to_string())?;
    }
    let report = build(&inputs, &set, Date::today_utc()).map_err(|e| e.to_string())?;
    let bytes: Vec<u8> = match format.as_str() {
        "text" => to_text(&report).into_bytes(),
        "json" => {
            let mut s =
                serde_json::to_string_pretty(&to_json(&report)).map_err(|e| e.to_string())?;
            s.push('\n');
            s.into_bytes()
        }
        "csv" => boq_csv(&report).map_err(|e| e.to_string())?.into_bytes(),
        other => return Err(format!("unknown format '{other}'; use text, json or csv")),
    };
    match out {
        Some(path) => {
            fs::write(&path, &bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))?
        }
        None => {
            use std::io::Write;
            std::io::stdout()
                .write_all(&bytes)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(2)
        }
    }
}
