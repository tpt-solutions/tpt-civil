//! `civil corridor FILE`: run several apps as one corridor (for example a road, a bridge and a
//! culvert on the same stretch), add up their bill of quantities, and check the chainage ranges
//! for overlaps.
//!
//! The corridor file is TOML:
//!
//! ```toml
//! name = "Option A"
//!
//! [[component]]
//! name = "Rural road"
//! app = "road"
//! input = "road.toml"          # the app's input file, relative to this file
//! start_m = 0
//! end_m = 2000
//!
//! [[component]]
//! name = "Bridge"
//! app = "bridge"
//! input = "bridge.toml"
//! start_m = 1200
//! end_m = 1280
//! total_path = "boq.total"     # optional; the BOQ total in the app's JSON (default boq.total)
//! ```
//!
//! Chainage: the start and end are declared in this file. A component can name its app's length
//! output with `length_path` (road: "derived.length_m"; bridge: "span.total_length_m"); the run
//! fails if that length differs from end_m minus start_m by more than 0.5 m. Components without
//! `length_path` are not read back. Costs are summed only when every component reports the same
//! currency. A component can cost part of an app's BOQ with `total_path`, for example
//! "boq.by_asset.culvert" from dam-culvert, which leaves out its dam and weir.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;
use serde_json::{json, Value};

use crate::sweep::{app_exe, load_base, run_json};

#[derive(Debug, Deserialize)]
struct CorridorFile {
    name: String,
    #[serde(default)]
    component: Vec<Component>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Component {
    pub name: String,
    pub app: String,
    pub input: String,
    pub start_m: f64,
    pub end_m: f64,
    #[serde(default = "default_total_path")]
    pub total_path: String,
    /// Optional: where the app's JSON gives its length in metres (for example "derived.length_m"
    /// for road, "span.total_length_m" for bridge). When set, the length must match end_m minus
    /// start_m to within 0.5 m, so the declared chainage cannot drift from the component's input.
    #[serde(default)]
    pub length_path: Option<String>,
}

fn default_total_path() -> String {
    "boq.total".into()
}

/// The BOQ object that holds a total's path: "boq.total" -> "boq"; "boq.by_asset.culvert" -> "boq".
fn boq_object_path(total_path: &str) -> &str {
    if let Some(i) = total_path.find(".by_asset") {
        return &total_path[..i];
    }
    total_path.rsplit_once('.').map_or("", |(p, _)| p)
}

/// Tolerance for a read-back length against the declared chainage, in metres.
pub const LENGTH_TOLERANCE_M: f64 = 0.5;

/// One component's result.
#[derive(Debug)]
pub struct Costed {
    pub name: String,
    pub app: String,
    pub start_m: f64,
    pub end_m: f64,
    pub total: f64,
    pub currency: String,
}

/// Two components whose declared chainage overlaps.
#[derive(Debug, Clone, PartialEq)]
pub struct Overlap {
    pub a: String,
    pub b: String,
    pub from_m: f64,
    pub to_m: f64,
}

/// Components whose declared chainage ranges overlap. Ranges that only touch are not overlaps.
pub fn overlaps(parts: &[(String, f64, f64)]) -> Vec<Overlap> {
    let mut out = Vec::new();
    for (i, (na, sa, ea)) in parts.iter().enumerate() {
        for (nb, sb, eb) in &parts[i + 1..] {
            let from = sa.max(*sb);
            let to = ea.min(*eb);
            if from < to {
                out.push(Overlap {
                    a: na.clone(),
                    b: nb.clone(),
                    from_m: from,
                    to_m: to,
                });
            }
        }
    }
    out
}

/// `civil corridor FILE [--format text|json] [--out FILE] [--as-of DATE]`
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let f = crate::flags(args, &["--format", "--as-of"], &[])?;
    let [file] = f.positional.as_slice() else {
        return Err("corridor needs one FILE".into());
    };
    let format = f.value("--format").unwrap_or("text");
    if format != "text" && format != "json" {
        return Err(format!("--format must be text or json, not '{format}'"));
    }
    let as_of = f.value("--as-of");
    if let Some(d) = as_of {
        tpt_civil_standards::Date::parse(d).map_err(|e| e.to_string())?;
    }
    let path = PathBuf::from(file);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let corridor: CorridorFile =
        toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let dir = path.parent().unwrap_or(Path::new("."));

    let mut results: Vec<Result<Costed, String>> = Vec::new();
    for c in &corridor.component {
        if c.end_m <= c.start_m {
            results.push(Err(format!(
                "{}: end_m must be greater than start_m",
                c.name
            )));
            continue;
        }
        results.push(cost(c, dir, as_of).map_err(|e| format!("{}: {e}", c.name)));
    }
    let ok: Vec<&Costed> = results.iter().filter_map(|r| r.as_ref().ok()).collect();
    let currencies: Vec<&str> = {
        let mut v: Vec<&str> = ok.iter().map(|c| c.currency.as_str()).collect();
        v.sort();
        v.dedup();
        v
    };
    let failed = results.iter().any(Result::is_err);
    let overlap_list = overlaps(
        &ok.iter()
            .map(|c| (c.name.clone(), c.start_m, c.end_m))
            .collect::<Vec<_>>(),
    );
    let total: Option<f64> =
        (currencies.len() == 1 && !failed).then(|| ok.iter().map(|c| c.total).sum());

    let out = if format == "json" {
        let mut s = serde_json::to_string_pretty(&to_json(
            &corridor.name,
            &results,
            &overlap_list,
            total,
            &currencies,
        ))
        .map_err(|e| e.to_string())?;
        s.push('\n');
        s
    } else {
        to_text(&corridor.name, &results, &overlap_list, total, &currencies)
    };
    print!("{out}");
    Ok(if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn cost(c: &Component, dir: &Path, as_of: Option<&str>) -> Result<Costed, String> {
    let exe = app_exe(&c.app)?;
    let input = dir.join(&c.input);
    let base = load_base(Some(&input))?;
    let report = run_json(&exe, &base, as_of)?;
    let pointer = format!("/{}", c.total_path.replace('.', "/"));
    let total = report
        .pointer(&pointer)
        .and_then(Value::as_f64)
        .ok_or_else(|| format!("no number at '{}' in the {} output", c.total_path, c.app))?;
    if let Some(lp) = &c.length_path {
        let length = report
            .pointer(&format!("/{}", lp.replace('.', "/")))
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("no number at '{lp}' in the {} output", c.app))?;
        let declared = c.end_m - c.start_m;
        if (length - declared).abs() > LENGTH_TOLERANCE_M {
            return Err(format!(
                "declared chainage is {declared:.1} m ({} to {}) but the {} input gives {length:.1} m",
                c.start_m, c.end_m, c.app
            ));
        }
    }
    // The currency sits in the BOQ object next to the total: "boq.total" -> "boq.currency".
    let parent = boq_object_path(&c.total_path);
    let currency_pointer = if parent.is_empty() {
        "/currency".to_string()
    } else {
        format!("/{}/currency", parent.replace('.', "/"))
    };
    let currency = report
        .pointer(&currency_pointer)
        .and_then(Value::as_str)
        .unwrap_or("unknown")
        .to_string();
    Ok(Costed {
        name: c.name.clone(),
        app: c.app.clone(),
        start_m: c.start_m,
        end_m: c.end_m,
        total,
        currency,
    })
}

fn money(v: f64) -> String {
    format!("{v:.2}")
}

/// The corridor as text: one row per component, then the overlaps and the total.
pub fn to_text(
    name: &str,
    results: &[Result<Costed, String>],
    overlaps: &[Overlap],
    total: Option<f64>,
    currencies: &[&str],
) -> String {
    let mut s = format!("CORRIDOR: {name}\n");
    s.push_str("  component            app           chainage (m)        BOQ total\n");
    for r in results {
        match r {
            Ok(c) => s.push_str(&format!(
                "  {:<20} {:<12}  {:>8} to {:<8}  {:>14} {}\n",
                c.name,
                c.app,
                c.start_m,
                c.end_m,
                money(c.total),
                c.currency
            )),
            Err(e) => s.push_str(&format!("  failed: {e}\n")),
        }
    }
    if overlaps.is_empty() {
        s.push_str("\nNo chainage overlaps.\n");
    } else {
        s.push_str("\nChainage overlaps (declared in this file; check each input agrees):\n");
        for o in overlaps {
            s.push_str(&format!(
                "  {} and {} both cover {} to {} m\n",
                o.a, o.b, o.from_m, o.to_m
            ));
        }
    }
    match (total, currencies) {
        (Some(t), [cur]) => s.push_str(&format!("\nTotal BOQ: {} {cur}\n", money(t))),
        (None, cs) if cs.len() > 1 => s.push_str(&format!(
            "\nNo total: components report different currencies ({}). Use one region profile for all.\n",
            cs.join(", ")
        )),
        _ => s.push_str("\nNo total: a component failed.\n"),
    }
    s.push_str("\nEach app's BOQ is indicative (concept level). See each component's \"Not checked\" list.\n");
    s
}

/// The corridor as JSON, for `civil diff` (for example, before and after a change to one component).
pub fn to_json(
    name: &str,
    results: &[Result<Costed, String>],
    overlaps: &[Overlap],
    total: Option<f64>,
    currencies: &[&str],
) -> Value {
    json!({
        "corridor": name,
        "components": results.iter().map(|r| match r {
            Ok(c) => json!({
                "name": c.name, "app": c.app, "start_m": c.start_m, "end_m": c.end_m,
                "length_m": c.end_m - c.start_m, "total": c.total, "currency": c.currency,
            }),
            Err(e) => json!({"error": e}),
        }).collect::<Vec<_>>(),
        "overlaps": overlaps.iter().map(|o| json!({
            "a": o.a, "b": o.b, "from_m": o.from_m, "to_m": o.to_m,
        })).collect::<Vec<_>>(),
        "currencies": currencies,
        "total": total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlaps_are_found_and_touching_ranges_are_not() {
        let parts = vec![
            ("road".to_string(), 0.0, 2000.0),
            ("bridge".to_string(), 1200.0, 1280.0),
            ("culvert".to_string(), 2000.0, 2010.0),
        ];
        let found = overlaps(&parts);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].a.as_str(), found[0].b.as_str()),
            ("road", "bridge")
        );
        assert_eq!((found[0].from_m, found[0].to_m), (1200.0, 1280.0));
    }

    #[test]
    fn a_component_file_takes_a_default_total_path() {
        let c: Component = toml::from_str(
            "name = \"r\"\napp = \"road\"\ninput = \"r.toml\"\nstart_m = 0\nend_m = 1\n",
        )
        .unwrap();
        assert_eq!(c.total_path, "boq.total");
        assert_eq!(c.length_path, None);
    }

    #[test]
    fn the_boq_object_holds_the_currency_for_sub_totals() {
        assert_eq!(boq_object_path("boq.total"), "boq");
        assert_eq!(boq_object_path("boq.by_asset.culvert"), "boq");
        assert_eq!(boq_object_path("total"), "");
    }

    #[test]
    fn length_path_is_read_when_given() {
        let c: Component = toml::from_str(
            "name = \"c\"\napp = \"dam-culvert\"\ninput = \"c.toml\"\nstart_m = 0\nend_m = 30\n\
             total_path = \"boq.by_asset.culvert\"\nlength_path = \"culvert.length_m\"\n",
        )
        .unwrap();
        assert_eq!(c.total_path, "boq.by_asset.culvert");
        assert_eq!(c.length_path.as_deref(), Some("culvert.length_m"));
    }
}
