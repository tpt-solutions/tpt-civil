//! road: concept-level rural road estimate. Currently runs the reference 2 km road only.
//!
//!   road --format text
//!   road --format json --out road.json

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use civil_standards::Date;
use road::{boq_csv, build_report, standards_from, to_json, to_text, RoadInputs};

const USAGE: &str = "\
road: concept-level rural road estimate (reference 2 km road; not a design tool)

USAGE:
  road [--format text|json|csv] [--out FILE] [--standards FILE]

  text (default) and json go to stdout unless --out is given. csv is the BOQ.
  -h, --help  show this help";

fn run(args: &[String]) -> Result<(), String> {
    let mut format = "text".to_string();
    let mut out: Option<PathBuf> = None;
    let mut standards_file: Option<PathBuf> = None;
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
                standards_file = Some(PathBuf::from(
                    args.get(i).ok_or("--standards needs a value")?,
                ));
            }
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += 1;
    }
    let road = RoadInputs::reference_rural_2km().map_err(|e| e.to_string())?;
    let standards = standards_from(standards_file.as_deref()).map_err(|e| e.to_string())?;
    let report = build_report(&road, &standards, Date::today_utc()).map_err(|e| e.to_string())?;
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
