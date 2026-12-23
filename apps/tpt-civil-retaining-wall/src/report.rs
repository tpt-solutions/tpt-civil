//! Report outputs: JSON, text, CSV, PDF and DXF. Every output carries the concept-level caveat
//! and the not-checked list (spec P5, 6). Rate warnings come from `date_checked`.
//!
//! `today` is passed in so that every output is a pure function of its inputs.

use serde_json::{json, Value};
use thiserror::Error;
use tpt_civil_boq::{Boq, BoqError};
use tpt_civil_core::ValidationError;
use tpt_civil_output::csv_table::csv_table;
use tpt_civil_output::dxf::{dxf_closed_polylines, DxfPolyline};
use tpt_civil_output::pdf::{text_pdf, PdfLine};
use tpt_civil_output::OutputError;
use tpt_civil_standards::{stale_warnings, Date, StandardsError, StandardsSet};

use crate::{boq, derive_from_raw, Derived, Params, RawParams, Standards, WallType};

pub const CAVEAT: &str = "Concept-level estimate for option comparison and cost planning. \
Not a construction design. Rates are indicative placeholders, not a tender price. \
Every quantity and cost must be checked by a qualified engineer before use.";

/// Spec 5.7: what this model does NOT check.
pub const NOT_CHECKED: [&str; 10] = [
    "Sliding",
    "Overturning",
    "Bearing pressure and eccentricity",
    "Global (slope) stability",
    "Settlement",
    "Seepage, uplift and drainage performance (static water pressure is included only when a water table depth is given)",
    "Drainage performance",
    "Seismic loading",
    "Deflection and crack control",
    "Reinforcement detailing",
];

#[derive(Debug, Error)]
pub enum ReportError {
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Standards(#[from] StandardsError),
    #[error(transparent)]
    Boq(#[from] BoqError),
}

/// Everything a report needs, computed once.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub standards_name: String,
    pub params: Params,
    pub derived: Derived,
    pub boq: Boq,
    pub warnings: Vec<String>,
}

/// Validate, derive, price and collect warnings.
pub fn build_report(
    raw: RawParams,
    set: &StandardsSet,
    today: Date,
) -> Result<Report, ReportError> {
    let standards = Standards::from_set(set)?;
    let (params, derived) = derive_from_raw(raw, &standards)?;
    let boq = boq(&derived, &standards)?;
    let mut warnings = stale_warnings(set, "rate_", today);
    if derived.rebar_t == 0.0 && params.wall_type == WallType::Cantilever {
        warnings.push("reinforcement quantity is zero for a cantilever wall".into());
    }
    if params.batter_m > 0.0 && params.wall_type == WallType::Gravity {
        warnings.push(
            "front batter applies to cantilever stems only; ignored for a gravity wall".into(),
        );
    }
    Ok(Report {
        standards_name: set.meta_text("name").unwrap_or("").to_string(),
        params,
        derived,
        boq,
        warnings,
    })
}

/// Machine-readable report. Field names are snake_case with unit suffixes (spec 8).
pub fn to_json(r: &Report) -> Value {
    let p = &r.params;
    let d = &r.derived;
    json!({
        "notice": {
            "concept_level": true,
            "caveat": CAVEAT,
            "not_checked": NOT_CHECKED,
        },
        "standards": r.standards_name,
        "inputs": {
            "wall_type": p.wall_type.as_str(),
            "height_m": p.height_m,
            "length_m": p.length_m,
            "surcharge_kpa": p.surcharge_kpa,
            "backfill_slope_deg": p.backfill_slope_deg,
            "water_table_depth_m": p.water_table_depth_m,
            "batter_m": p.batter_m,
        },
        "derived": {
            "wall_type": d.wall_type.as_str(),
            "retained_height_m": d.retained_height_m,
            "total_height_m": d.total_height_m,
            "length_m": d.length_m,
            "stem_thickness_m": d.stem_thickness_m,
            "base_width_m": d.base_width_m,
            "base_thickness_m": d.base_thickness_m,
            "face_area_m2": d.face_area_m2,
            "concrete_m3": d.concrete_m3,
            "rebar_t": d.rebar_t,
            "formwork_m2": d.formwork_m2,
            "excavation_m3": d.excavation_m3,
            "drain_m": d.drain_m,
            "ka_effective": d.ka_effective,
            "earth_thrust_kn_per_m": d.earth_thrust_kn_per_m,
            "groundwater_thrust_kn_per_m": d.groundwater_thrust_kn_per_m,
            "ultimate_thrust_kn_per_m": d.ultimate_thrust_kn_per_m,
        },
        "boq": {
            "lines": r.boq.lines.iter().map(|l| json!({
                "item": l.item,
                "quantity": l.quantity,
                "unit": l.unit,
                "rate": l.rate,
                "cost": l.cost,
            })).collect::<Vec<_>>(),
            "currency": r.boq.currency_label, "total": r.boq.total,
            "cost_per_m2_face": r.boq.cost_per_main_unit,
        },
        "warnings": r.warnings,
    })
}

/// Human-readable report for the terminal.
pub fn to_text(r: &Report) -> String {
    let p = &r.params;
    let d = &r.derived;
    let mut s = String::new();
    s.push_str("RETAINING WALL: CONCEPT-LEVEL ESTIMATE\n");
    s.push_str(&format!("{CAVEAT}\n\n"));
    s.push_str(&format!(
        "Inputs: {} wall, height {:.2} m, length {:.2} m, surcharge {:.2} kPa\n",
        p.wall_type.as_str(),
        p.height_m,
        p.length_m,
        p.surcharge_kpa
    ));
    // Optional inputs are shown only when they are used, so the reference output is unchanged.
    let mut options = Vec::new();
    if p.backfill_slope_deg > 0.0 {
        options.push(format!("backfill slope {:.1} deg", p.backfill_slope_deg));
    }
    if let Some(depth) = p.water_table_depth_m {
        options.push(format!("water table {:.2} m below top", depth));
    }
    if p.batter_m > 0.0 {
        options.push(format!("front batter {:.2} m", p.batter_m));
    }
    if !options.is_empty() {
        s.push_str(&format!("Options: {}\n", options.join(", ")));
    }
    s.push('\n');
    s.push_str("Derived\n");
    s.push_str(&format!(
        "  stem thickness        {:>10.3} m\n",
        d.stem_thickness_m
    ));
    s.push_str(&format!(
        "  base width            {:>10.3} m\n",
        d.base_width_m
    ));
    s.push_str(&format!(
        "  base thickness        {:>10.3} m\n",
        d.base_thickness_m
    ));
    s.push_str(&format!(
        "  total height          {:>10.3} m\n",
        d.total_height_m
    ));
    s.push_str(&format!(
        "  face area             {:>10.2} m2\n",
        d.face_area_m2
    ));
    s.push_str(&format!(
        "  earth thrust          {:>10.2} kN/m\n",
        d.earth_thrust_kn_per_m
    ));
    s.push_str(&format!(
        "  ultimate thrust       {:>10.2} kN/m\n\n",
        d.ultimate_thrust_kn_per_m
    ));
    s.push_str(&format!("Indicative BOQ ({})\n", r.boq.currency_label));
    s.push_str(&format!("{}\n\n", r.boq));
    s.push_str("Not checked\n");
    for item in NOT_CHECKED {
        s.push_str(&format!("  - {item}\n"));
    }
    if !r.warnings.is_empty() {
        s.push_str("\nWarnings\n");
        for w in &r.warnings {
            s.push_str(&format!("  ! {w}\n"));
        }
    }
    s
}

/// BOQ as CSV.
pub fn boq_csv(r: &Report) -> Result<String, OutputError> {
    let mut rows: Vec<Vec<String>> = r
        .boq
        .lines
        .iter()
        .map(|l| {
            vec![
                l.item.clone(),
                format!("{:.2}", l.quantity),
                l.unit.to_string(),
                format!("{:.2}", l.rate),
                format!("{:.2}", l.cost),
            ]
        })
        .collect();
    rows.push(vec![
        format!("Total ({})", r.boq.currency_label),
        String::new(),
        String::new(),
        String::new(),
        format!("{:.2}", r.boq.total),
    ]);
    csv_table(&["item", "quantity", "unit", "rate", "cost"], &rows)
}

/// XLSX workbook: a BOQ sheet (numbers stay numeric) and a Notice sheet with the caveat,
/// the not-checked list, the standards name and the warnings.
pub fn boq_xlsx(r: &Report) -> Vec<u8> {
    use tpt_civil_output::xlsx::{workbook_bytes, Cell, Sheet};

    let text = |s: &str| Cell::Text(s.to_string());
    let mut boq_rows = vec![vec![
        text("Item"),
        text("Quantity"),
        text("Unit"),
        text(&format!("Rate ({})", r.boq.currency_label)),
        text(&format!("Cost ({})", r.boq.currency_label)),
    ]];
    for l in &r.boq.lines {
        boq_rows.push(vec![
            text(&l.item),
            Cell::Number(l.quantity),
            text(l.unit),
            Cell::Number(l.rate),
            Cell::Number(l.cost),
        ]);
    }
    boq_rows.push(vec![
        text(&format!("Total ({})", r.boq.currency_label)),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Number(r.boq.total),
    ]);
    boq_rows.push(vec![
        text(&format!("Cost per {}", r.boq.main_unit)),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Number(r.boq.cost_per_main_unit),
    ]);

    let mut notice = vec![
        vec![text("Concept-level estimate"), text(CAVEAT)],
        vec![text("Standards"), text(&r.standards_name)],
        vec![Cell::Empty],
        vec![text("Not checked")],
    ];
    notice.extend(NOT_CHECKED.iter().map(|item| vec![Cell::Empty, text(item)]));
    if !r.warnings.is_empty() {
        notice.push(vec![Cell::Empty]);
        notice.push(vec![text("Warnings")]);
        notice.extend(r.warnings.iter().map(|w| vec![Cell::Empty, text(w)]));
    }

    workbook_bytes(&[
        Sheet {
            name: "BOQ".into(),
            rows: boq_rows,
        },
        Sheet {
            name: "Notice".into(),
            rows: notice,
        },
    ])
}

/// One-page PDF: caveat and not-checked list first, then results and warnings.
pub fn to_pdf(r: &Report, basis: &str) -> Vec<u8> {
    let p = &r.params;
    let d = &r.derived;
    let mut lines = vec![
        PdfLine::heading("Retaining wall: concept-level estimate"),
        PdfLine::text(format!(
            "{} wall, height {:.2} m, length {:.2} m, surcharge {:.2} kPa. Standards: {}.",
            p.wall_type.as_str(),
            p.height_m,
            p.length_m,
            p.surcharge_kpa,
            r.standards_name
        ))
        .gap(2.0),
        PdfLine::text(format!("Design basis: {basis}")).gap(8.0),
        PdfLine::heading("Notice"),
    ];
    for l in wrap(CAVEAT, 92) {
        lines.push(PdfLine::text(l));
    }
    lines.push(PdfLine::text("Not checked:").gap(2.0));
    for item in NOT_CHECKED {
        lines.push(PdfLine::text(format!("  - {item}")));
    }
    lines.push(PdfLine::heading("Results").gap(0.0));
    lines.push(PdfLine::text(format!(
        "Total height {:.3} m; stem {:.3} m; base {:.3} m wide, {:.3} m thick.",
        d.total_height_m, d.stem_thickness_m, d.base_width_m, d.base_thickness_m
    )));
    lines.push(PdfLine::text(format!(
        "Face area {:.2} m2; concrete {:.2} m3; reinforcement {:.3} t; formwork {:.2} m2.",
        d.face_area_m2, d.concrete_m3, d.rebar_t, d.formwork_m2
    )));
    lines.push(PdfLine::text(format!(
        "Earth thrust {:.2} kN/m; ultimate {:.2} kN/m.",
        d.earth_thrust_kn_per_m, d.ultimate_thrust_kn_per_m
    )));
    lines.push(PdfLine::heading(format!("Indicative BOQ ({})", r.boq.currency_label)).gap(0.0));
    for l in &r.boq.lines {
        lines.push(PdfLine::text(format!(
            "{}: {:.2} {} at {:.2} = {:.2}",
            l.item, l.quantity, l.unit, l.rate, l.cost
        )));
    }
    lines.push(
        PdfLine::text(format!(
            "Total {:.2}. Cost per m2 of face {:.2}.",
            r.boq.total, r.boq.cost_per_main_unit
        ))
        .gap(6.0),
    );
    if !r.warnings.is_empty() {
        lines.push(PdfLine::heading("Warnings"));
        for w in &r.warnings {
            for (i, l) in wrap(w, 92).into_iter().enumerate() {
                lines.push(PdfLine::text(if i == 0 {
                    format!("! {l}")
                } else {
                    format!("  {l}")
                }));
            }
        }
    }
    text_pdf(&lines)
}

/// Cross-section of the wall profile, in metres, origin at the toe at the base.
/// Schematic: the retained side is on the right. Not to scale in any drawing sheet.
pub fn cross_section_dxf(d: &Derived) -> String {
    let b = d.base_width_m;
    let h = d.total_height_m;
    let points = match d.wall_type {
        WallType::Cantilever => {
            let t = d.stem_thickness_m;
            let tb = d.base_thickness_m;
            vec![
                (0.0, 0.0),
                (b, 0.0),
                (b, h),
                (b - t, h),
                (b - t, tb),
                (0.0, tb),
            ]
        }
        WallType::Gravity => {
            let top = d.stem_thickness_m;
            vec![(0.0, 0.0), (b, 0.0), (b, h), (b - top, h)]
        }
    };
    dxf_closed_polylines(&[DxfPolyline {
        layer: "WALL-PROFILE".into(),
        points,
    }])
}

/// Word-wrap to at most `width` characters per line. Long single words are not split.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if !current.is_empty() && current.len() + 1 + word.len() > width {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference_standards;

    fn report(raw: RawParams) -> Report {
        let set = reference_standards().unwrap();
        build_report(raw, &set, Date::parse("2026-12-23").unwrap()).unwrap()
    }

    #[test]
    fn every_output_carries_caveat_and_not_checked() {
        let r = report(RawParams::default());
        let text = to_text(&r);
        assert!(text.contains("Concept-level"));
        assert!(text.contains("Sliding"));
        let json = to_json(&r);
        assert_eq!(json["notice"]["concept_level"], true);
        assert_eq!(
            json["notice"]["not_checked"].as_array().unwrap().len(),
            NOT_CHECKED.len()
        );
        let pdf = String::from_utf8_lossy(&to_pdf(&r, "sha256:test")).into_owned();
        assert!(pdf.contains("Not checked:"));
    }

    #[test]
    fn unreviewed_rates_produce_warnings() {
        let r = report(RawParams::default());
        assert!(r
            .warnings
            .iter()
            .any(|w| w.contains("rate_concrete_per_m3") && w.contains("not yet reviewed")));
    }

    #[test]
    fn csv_has_header_five_lines_and_total() {
        let csv = boq_csv(&report(RawParams::default())).unwrap();
        let rows: Vec<&str> = csv.lines().collect();
        assert_eq!(rows[0], "item,quantity,unit,rate,cost");
        assert_eq!(rows.len(), 1 + 5 + 1);
        assert!(rows.last().unwrap().starts_with("Total (NZD ex GST),"));
    }

    #[test]
    fn dxf_cantilever_profile_has_six_vertices() {
        let r = report(RawParams::default());
        let dxf = cross_section_dxf(&r.derived);
        assert!(dxf.contains("90\n6\n"));
        assert!(dxf.contains("$INSUNITS\n70\n6\n"));
    }

    #[test]
    fn wrap_keeps_words_and_limits_width() {
        let lines = wrap("one two three four five", 9);
        assert_eq!(lines, vec!["one two", "three", "four five"]);
        assert!(lines.iter().all(|l| l.len() <= 9));
    }
}
