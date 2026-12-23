//! retaining-wall: concept-level sizing and indicative BOQ from the command line.
//!
//! Example:
//!   retaining-wall --type cantilever --height 3 --length 30 --format json
//!   retaining-wall --type gravity --height 4 --format pdf --out wall.pdf
//!   retaining-wall --input examples/retaining-wall/tall-cantilever.toml --as-of 2026-12-23

use std::process::ExitCode;

use tpt_civil_cli::{
    design_basis, json_bytes, json_with_basis, main_with, parse_num, read_text, text_with_basis,
    write_output, Common,
};
use tpt_civil_retaining_wall::report::{self, Report};
use tpt_civil_retaining_wall::REFERENCE_NZ_TOML;
use tpt_civil_retaining_wall::{standards_from, RawParams};

const USAGE: &str = "\
retaining-wall: concept-level retaining wall sizing (not a design tool)

USAGE:
  retaining-wall [--input FILE] [--type cantilever|gravity] [--height M] [--length M]
                 [--surcharge KPA] [--slope DEG] [--water-table M] [--batter M]
                 [--format text|json|csv|pdf|dxf|xlsx] [--out FILE] [--as-of DATE]

OPTIONS:
  --input      inputs from a TOML file (keys as below); flags override it
  --type       cantilever (default) or gravity
  --height     retained height, 0.5 to 12 m (default 3)
  --length     wall length, 1 to 5000 m (default 30)
  --surcharge  live surcharge behind the wall, 0 to 50 kPa (default 10)
  --slope      backfill slope above level, 0 to 20 degrees, and below the friction angle (default 0)
  --water-table depth from the retained ground to the water table, 0 to the wall height (default: none)
  --batter     front batter of a cantilever stem, 0 to 10% of height (default 0)
  --format     text (default), json, csv (BOQ) to stdout; pdf, dxf and xlsx need --out

Values outside the ranges are rejected, not clamped.";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Format {
    Text,
    Json,
    Csv,
    Pdf,
    Dxf,
    Xlsx,
}

fn parse_format(s: &str) -> Result<Format, String> {
    Ok(match s {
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
    })
}

/// Apply the wall's own flags on top of `raw` (from `--input`, or the defaults).
fn apply_flags(raw: &mut RawParams, rest: &[String]) -> Result<(), String> {
    let mut i = 0;
    while i < rest.len() {
        let arg = &rest[i];
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = || -> Result<String, String> {
            if let Some(v) = &inline {
                return Ok(v.clone());
            }
            i += 1;
            rest.get(i)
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
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += 1;
    }
    Ok(())
}

fn run(common: &Common, rest: &[String]) -> Result<(), String> {
    let format = parse_format(common.format_or("text"))?;
    if matches!(format, Format::Pdf | Format::Dxf | Format::Xlsx) && common.out.is_none() {
        return Err("this format writes a binary or drawing file; give --out FILE".into());
    }
    let mut raw = match &common.input {
        Some(path) => RawParams::from_toml_str(&read_text(path)?)?,
        None => RawParams::default(),
    };
    apply_flags(&mut raw, rest)?;

    let set = standards_from(common.standards.as_deref()).map_err(|e| e.to_string())?;
    let report: Report =
        report::build_report(raw, &set, common.as_of()).map_err(|e| e.to_string())?;

    tpt_civil_cli::explain(common, &set, &report.derived.formulas);
    let basis = design_basis("retaining-wall", common, REFERENCE_NZ_TOML)?;
    let bytes: Vec<u8> = match format {
        Format::Text => text_with_basis(report::to_text(&report), &basis).into_bytes(),
        Format::Json => json_bytes(&json_with_basis(report::to_json(&report), &basis))?,
        Format::Csv => report::boq_csv(&report)
            .map_err(|e| e.to_string())?
            .into_bytes(),
        Format::Pdf => report::to_pdf(&report, &basis),
        Format::Dxf => report::cross_section_dxf(&report.derived).into_bytes(),
        Format::Xlsx => report::boq_xlsx(&report),
    };
    write_output(&bytes, common.out.as_deref())
}

fn main() -> ExitCode {
    main_with(USAGE, run)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_starter_file_parses_to_the_default_wall() {
        let raw = RawParams::from_toml_str(include_str!("../data/input-template.toml")).unwrap();
        assert_eq!(raw.wall_type.as_deref(), Some("cantilever"));
        assert_eq!(raw.height_m, Some(3.0));
        assert_eq!(raw.length_m, Some(30.0));
        assert_eq!(raw.surcharge_kpa, Some(10.0));
        assert_eq!(raw.backfill_slope_deg, None);
    }

    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn flags_apply_with_separate_and_inline_values() {
        let mut raw = RawParams::default();
        apply_flags(&mut raw, &args("--type gravity --height=4 --length 20")).unwrap();
        assert_eq!(raw.wall_type.as_deref(), Some("gravity"));
        assert_eq!(raw.height_m, Some(4.0));
        assert_eq!(raw.length_m, Some(20.0));
    }

    #[test]
    fn flags_override_the_input_file() {
        let mut raw = RawParams::from_toml_str("height_m = 3.0\nlength_m = 30.0\n").unwrap();
        apply_flags(&mut raw, &args("--height 5")).unwrap();
        assert_eq!(raw.height_m, Some(5.0));
        assert_eq!(raw.length_m, Some(30.0));
    }

    #[test]
    fn input_file_rejects_unknown_keys_and_bad_values() {
        assert!(RawParams::from_toml_str("hieght_m = 3.0\n").is_err());
        assert!(RawParams::from_toml_str("height_m = \"tall\"\n").is_err());
    }

    #[test]
    fn bad_flags_are_errors() {
        let mut raw = RawParams::default();
        assert!(apply_flags(&mut raw, &args("--height")).is_err());
        assert!(apply_flags(&mut raw, &args("--height abc")).is_err());
        assert!(apply_flags(&mut raw, &args("--frobnicate 1")).is_err());
        assert!(parse_format("xml").is_err());
    }
}
