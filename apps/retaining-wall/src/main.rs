//! retaining-wall: concept-level sizing and indicative BOQ from the command line.
//!
//! Example:
//!   retaining-wall --type cantilever --height 3 --length 30 --format json
//!   retaining-wall --type gravity --height 4 --format pdf --out wall.pdf

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use civil_standards::Date;
use retaining_wall::report::{self, Report};
use retaining_wall::{standards_from, RawParams};

const USAGE: &str = "\
retaining-wall: concept-level retaining wall sizing (not a design tool)

USAGE:
  retaining-wall [--type cantilever|gravity] [--height M] [--length M] [--surcharge KPA]
                 [--slope DEG] [--water-table M] [--batter M]
                 [--format text|json|csv|pdf|dxf|xlsx] [--out FILE]

OPTIONS:
  --type       cantilever (default) or gravity
  --height     retained height, 0.5 to 12 m (default 3)
  --length     wall length, 1 to 5000 m (default 30)
  --surcharge  live surcharge behind the wall, 0 to 50 kPa (default 10)
  --slope      backfill slope above level, 0 to 20 degrees, and below the friction angle (default 0)
  --water-table depth from the retained ground to the water table, 0 to the wall height (default: none)
  --batter     front batter of a cantilever stem, 0 to 10% of height (default 0)
  --format     text (default), json, csv (BOQ) to stdout; pdf, dxf and xlsx need --out
  --out        write to FILE instead of stdout
  -h, --help   show this help

Values outside the ranges are rejected, not clamped.";

#[derive(Debug, PartialEq)]
struct Cli {
    raw: RawParams,
    format: Format,
    out: Option<PathBuf>,
    standards: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Text,
    Json,
    Csv,
    Pdf,
    Dxf,
    Xlsx,
}

/// Parse arguments. `Ok(None)` means help was requested.
fn parse_args(args: &[String]) -> Result<Option<Cli>, String> {
    let mut raw = RawParams::default();
    let mut format = Format::Text;
    let mut out = None;
    let mut standards = None;
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if arg == "-h" || arg == "--help" {
            return Ok(None);
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = || -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match name {
            "--type" => raw.wall_type = Some(value()?),
            "--height" => raw.height_m = Some(parse_num(name, &value()?)?),
            "--length" => raw.length_m = Some(parse_num(name, &value()?)?),
            "--surcharge" => raw.surcharge_kpa = Some(parse_num(name, &value()?)?),
            "--slope" => raw.backfill_slope_deg = Some(parse_num(name, &value()?)?),
            "--water-table" => raw.water_table_depth_m = Some(parse_num(name, &value()?)?),
            "--batter" => raw.batter_m = Some(parse_num(name, &value()?)?),
            "--format" => {
                format = match value()?.as_str() {
                    "text" => Format::Text,
                    "json" => Format::Json,
                    "csv" => Format::Csv,
                    "pdf" => Format::Pdf,
                    "dxf" => Format::Dxf,
                    "xlsx" => Format::Xlsx,
                    other => {
                        return Err(format!(
                            "unknown format '{other}'; use text, json, csv, pdf, dxf or xlsx"
                        ))
                    }
                }
            }
            "--out" => out = Some(PathBuf::from(value()?)),
            "--standards" => standards = Some(PathBuf::from(value()?)),
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += 1;
    }
    if matches!(format, Format::Pdf | Format::Dxf | Format::Xlsx) && out.is_none() {
        return Err(format!(
            "--format {} writes a binary or drawing file; give --out FILE",
            format_name(format)
        ));
    }
    Ok(Some(Cli {
        raw,
        format,
        out,
        standards,
    }))
}

fn format_name(f: Format) -> &'static str {
    match f {
        Format::Text => "text",
        Format::Json => "json",
        Format::Csv => "csv",
        Format::Pdf => "pdf",
        Format::Dxf => "dxf",
        Format::Xlsx => "xlsx",
    }
}

fn parse_num(name: &str, s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .map_err(|_| format!("{name} must be a number; got '{s}'"))
}

fn run(args: &[String]) -> Result<(), String> {
    let Some(cli) = parse_args(args)? else {
        println!("{USAGE}");
        return Ok(());
    };
    let set = standards_from(cli.standards.as_deref()).map_err(|e| e.to_string())?;
    let report: Report =
        report::build_report(cli.raw, &set, Date::today_utc()).map_err(|e| e.to_string())?;

    let bytes: Vec<u8> = match cli.format {
        Format::Text => report::to_text(&report).into_bytes(),
        Format::Json => {
            let mut s = serde_json::to_string_pretty(&report::to_json(&report))
                .map_err(|e| e.to_string())?;
            s.push('\n');
            s.into_bytes()
        }
        Format::Csv => report::boq_csv(&report)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        Format::Pdf => report::to_pdf(&report),
        Format::Dxf => report::cross_section_dxf(&report.derived).into_bytes(),
        Format::Xlsx => report::boq_xlsx(&report),
    };

    match cli.out {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn parses_flags_with_separate_and_inline_values() {
        let cli = parse_args(&args("--type gravity --height=4 --length 20 --format json"))
            .unwrap()
            .unwrap();
        assert_eq!(cli.raw.wall_type.as_deref(), Some("gravity"));
        assert_eq!(cli.raw.height_m, Some(4.0));
        assert_eq!(cli.format, Format::Json);
        assert!(cli.out.is_none());
    }

    #[test]
    fn help_and_errors() {
        assert!(parse_args(&args("--help")).unwrap().is_none());
        assert!(parse_args(&args("--height")).is_err());
        assert!(parse_args(&args("--height abc")).is_err());
        assert!(parse_args(&args("--format xml")).is_err());
        assert!(
            parse_args(&args("--format pdf")).is_err(),
            "pdf needs --out"
        );
        assert!(parse_args(&args("--frobnicate 1")).is_err());
    }
}
