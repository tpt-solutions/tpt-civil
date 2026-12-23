//! bridge: concept-level road bridge estimate.
//!
//!   bridge                                  # reference 3-span beam bridge, text
//!   bridge --type box --spans 40,60,40 --width 12 --format json --out box.json

use std::process::ExitCode;

use tpt_civil_bridge::{
    boq_csv, build, standards_from, to_json, to_text, BridgeInputs, Foundation, SuperType,
};
use tpt_civil_cli::{
    design_basis, json_bytes, json_with_basis, main_with, parse_num, read_text,
    require_out_for_pdf, text_with_basis, write_output, Common,
};
use tpt_civil_output::pdf::text_report_pdf;

const USAGE: &str = "\
bridge: concept-level road bridge estimate (not a structural design)

USAGE:
  bridge [OPTIONS] [--format text|json|csv|pdf] [--out FILE] [--standards FILE] [--as-of DATE]

OPTIONS (defaults give the reference 3-span beam bridge):
  --type        slab|beam|box|truss|arch|cable      (beam)
  --spans       comma-separated span lengths, m     (30,40,30)
  --skew        skew angle, -45 to 45 degrees       (0)
  --width       deck width, 4 to 30 m               (10.5)
  --clearance   soffit to ground, 0 to 30 m         (5)
  --column      square column width, 0.6 to 3 m     (1.2)
  --foundation  piles|pads                          (piles)
  --pile-length pile length, 3 to 40 m              (12)

  text (default) and json go to stdout unless --out is given. csv is the BOQ. pdf is a binary file: give --out FILE.";

/// Apply the bridge's own flags to `inputs`. Returns whether any were given.
fn apply_flags(inputs: &mut BridgeInputs, rest: &[String]) -> Result<bool, String> {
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
            "--type" => {
                inputs.superstructure = SuperType::parse(&value).map_err(|e| e.to_string())?
            }
            "--spans" => {
                inputs.span_lengths_m = value
                    .split(',')
                    .map(|s| parse_num("--spans", s.trim()))
                    .collect::<Result<Vec<_>, _>>()?
            }
            "--skew" => inputs.skew_deg = parse_num("--skew", &value)?,
            "--width" => inputs.deck_width_m = parse_num("--width", &value)?,
            "--clearance" => inputs.clearance_m = parse_num("--clearance", &value)?,
            "--column" => inputs.column_width_m = parse_num("--column", &value)?,
            "--foundation" => {
                inputs.foundation = Foundation::parse(&value).map_err(|e| e.to_string())?
            }
            "--pile-length" => inputs.pile_length_m = parse_num("--pile-length", &value)?,
            other => return Err(format!("unknown option '{other}'\n\n{USAGE}")),
        }
        i += step;
    }
    Ok(!rest.is_empty())
}

fn run(common: &Common, rest: &[String]) -> Result<(), String> {
    let mut inputs = match &common.input {
        Some(path) => tpt_civil_bridge::input_file::from_toml_str(&read_text(path)?)?,
        None => BridgeInputs::reference_three_span_beam(),
    };
    // Flags override the file. Without a file, a bridge given by flags is named as custom.
    let flags_given = apply_flags(&mut inputs, rest)?;
    if flags_given && common.input.is_none() {
        inputs.name = "Custom bridge".into();
    }
    let set = standards_from(common.standards.as_deref()).map_err(|e| e.to_string())?;
    let model = build(&inputs, &set, common.as_of()).map_err(|e| e.to_string())?;
    tpt_civil_cli::explain(common, &set, &model.formulas);
    require_out_for_pdf(common)?;
    let basis = design_basis("bridge", common, tpt_civil_bridge::REFERENCE_NZ_TOML)?;
    let bytes: Vec<u8> = match common.format_or("text") {
        "text" => text_with_basis(to_text(&model), &basis).into_bytes(),
        "json" => json_bytes(&json_with_basis(to_json(&model), &basis))?,
        "pdf" => text_report_pdf(&text_with_basis(to_text(&model), &basis)),
        "csv" => boq_csv(&model).map_err(|e| e.to_string())?.into_bytes(),
        other => return Err(format!("unknown format '{other}'; use text, json or csv")),
    };
    write_output(&bytes, common.out.as_deref())
}

fn main() -> ExitCode {
    main_with(USAGE, run)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn no_flags_keeps_the_reference_bridge() {
        let mut b = BridgeInputs::reference_three_span_beam();
        assert!(!apply_flags(&mut b, &[]).unwrap());
    }

    #[test]
    fn flags_change_the_bridge_and_bad_values_are_errors() {
        let mut b = BridgeInputs::reference_three_span_beam();
        assert!(apply_flags(&mut b, &args("--spans 40,60,40 --width=12")).unwrap());
        assert_eq!(b.span_lengths_m, vec![40.0, 60.0, 40.0]);
        assert_eq!(b.deck_width_m, 12.0);
        assert!(apply_flags(&mut b, &args("--width")).is_err());
        assert!(apply_flags(&mut b, &args("--spans 40,x")).is_err());
        assert!(apply_flags(&mut b, &args("--frobnicate 1")).is_err());
    }
}
