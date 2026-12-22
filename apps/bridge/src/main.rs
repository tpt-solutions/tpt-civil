//! bridge: concept-level road bridge estimate.
//!
//!   bridge                                  # reference 3-span beam bridge, text
//!   bridge --type box --spans 40,60,40 --width 12 --format json --out box.json

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use bridge::{
    boq_csv, build, standards_from, to_json, to_text, BridgeInputs, Foundation, SuperType,
};
use civil_standards::Date;

const USAGE: &str = "\
bridge: concept-level road bridge estimate (not a structural design)

USAGE:
  bridge [OPTIONS]

OPTIONS (defaults give the reference 3-span beam bridge):
  --type        slab|beam|box|truss|arch|cable      (beam)
  --spans       comma-separated span lengths, m     (30,40,30)
  --skew        skew angle, -45 to 45 degrees       (0)
  --width       deck width, 4 to 30 m               (10.5)
  --clearance   soffit to ground, 0 to 30 m         (5)
  --column      square column width, 0.6 to 3 m     (1.2)
  --foundation  piles|pads                          (piles)
  --pile-length pile length, 3 to 40 m              (12)
  --format      text (default), json, csv
  --out FILE    write to FILE instead of stdout
  -h, --help    show this help";

fn num(name: &str, s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .map_err(|_| format!("{name} must be a number; got '{s}'"))
}

fn run(args: &[String]) -> Result<(), String> {
    let mut inputs = BridgeInputs::reference_three_span_beam();
    let mut format = "text".to_string();
    let mut out: Option<PathBuf> = None;
    let mut standards: Option<PathBuf> = None;
    let mut custom = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        if flag == "-h" || flag == "--help" {
            println!("{USAGE}");
            return Ok(());
        }
        i += 1;
        if !matches!(flag, "--format" | "--out" | "--standards") {
            custom = true;
        }
        let value = args
            .get(i)
            .cloned()
            .ok_or_else(|| format!("{flag} needs a value"))?;
        match flag {
            "--type" => {
                inputs.superstructure = SuperType::parse(&value).map_err(|e| e.to_string())?
            }
            "--spans" => {
                inputs.span_lengths_m = value
                    .split(',')
                    .map(|s| num("--spans", s.trim()))
                    .collect::<Result<Vec<_>, _>>()?
            }
            "--skew" => inputs.skew_deg = num("--skew", &value)?,
            "--width" => inputs.deck_width_m = num("--width", &value)?,
            "--clearance" => inputs.clearance_m = num("--clearance", &value)?,
            "--column" => inputs.column_width_m = num("--column", &value)?,
            "--foundation" => {
                inputs.foundation = Foundation::parse(&value).map_err(|e| e.to_string())?
            }
            "--pile-length" => inputs.pile_length_m = num("--pile-length", &value)?,
            "--format" => format = value,
            "--out" => out = Some(PathBuf::from(value)),
            "--standards" => standards = Some(PathBuf::from(value)),
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += 1;
    }
    if custom {
        inputs.name = "Custom bridge".into();
    }
    let set = standards_from(standards.as_deref()).map_err(|e| e.to_string())?;
    let model = build(&inputs, &set, Date::today_utc()).map_err(|e| e.to_string())?;
    let bytes: Vec<u8> = match format.as_str() {
        "text" => to_text(&model).into_bytes(),
        "json" => {
            let mut s =
                serde_json::to_string_pretty(&to_json(&model)).map_err(|e| e.to_string())?;
            s.push('\n');
            s.into_bytes()
        }
        "csv" => boq_csv(&model).map_err(|e| e.to_string())?.into_bytes(),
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
