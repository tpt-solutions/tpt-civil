//! `civil tornado`: for each input, run the app at its low and high value (everything else at the
//! base), and rank the inputs by how far one objective moves. The widest bar is the input that
//! moves the answer most.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

use crate::sweep::{app_exe, evaluate, load_base, set_path, Objective};

/// One input to vary: its key, and the low and high values to try.
#[derive(Debug, Clone, PartialEq)]
pub struct Vary {
    pub key: String,
    pub low: f64,
    pub high: f64,
}

/// Parse `KEY:LOW:HIGH` (the key may be dotted; it may not contain `:`).
pub fn parse_vary(s: &str) -> Result<Vary, String> {
    let parts: Vec<&str> = s.rsplitn(3, ':').collect();
    let [high, low, key] = parts.as_slice() else {
        return Err(format!("--vary '{s}' needs KEY:LOW:HIGH"));
    };
    let num = |v: &str| {
        v.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or_else(|| format!("--vary '{s}': '{v}' is not a number"))
    };
    if key.is_empty() || key.split('.').any(|k| k.is_empty()) {
        return Err(format!("--vary '{s}': the key is not a dotted key"));
    }
    Ok(Vary {
        key: key.to_string(),
        low: num(low)?,
        high: num(high)?,
    })
}

/// One row of the result: the objective at the low and high values, and the swing between them.
#[derive(Debug)]
pub struct Row {
    pub vary: Vary,
    pub low: Result<f64, String>,
    pub high: Result<f64, String>,
}

impl Row {
    /// The distance between the two runs, when both succeeded.
    pub fn swing(&self) -> Option<f64> {
        match (&self.low, &self.high) {
            (Ok(a), Ok(b)) => Some((b - a).abs()),
            _ => None,
        }
    }
}

/// `civil tornado --app APP --vary KEY:LOW:HIGH ... --objective PATH:min [--input FILE] ...`
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let f = crate::flags(
        args,
        &[
            "--app",
            "--input",
            "--vary",
            "--objective",
            "--as-of",
            "--format",
        ],
        &[],
    )?;
    if let Some(extra) = f.positional.first() {
        return Err(format!("unexpected argument '{extra}'"));
    }
    let app = f.value("--app").ok_or("tornado needs --app APP")?;
    crate::app_profiles(Some(app))?;
    let varies: Vec<Vary> = f
        .values
        .iter()
        .filter(|(n, _)| n == "--vary")
        .map(|(_, v)| parse_vary(v))
        .collect::<Result<_, _>>()?;
    if varies.is_empty() {
        return Err("tornado needs at least one --vary KEY:LOW:HIGH".into());
    }
    let objectives: Vec<Objective> = f
        .values
        .iter()
        .filter(|(n, _)| n == "--objective")
        .map(|(_, v)| Objective::parse(v))
        .collect::<Result<_, _>>()?;
    let [objective] = objectives.as_slice() else {
        return Err("tornado needs exactly one --objective PATH:min|max".into());
    };
    let format = f.value("--format").unwrap_or("text");
    if format != "text" && format != "json" {
        return Err(format!("--format must be text or json, not '{format}'"));
    }
    let as_of = f.value("--as-of");
    if let Some(d) = as_of {
        tpt_civil_standards::Date::parse(d).map_err(|e| e.to_string())?;
    }
    let input: Option<PathBuf> = f.value("--input").map(PathBuf::from);

    let exe = app_exe(app)?;
    let base = load_base(input.as_deref())?;
    let base_value = evaluate(&exe, &base, std::slice::from_ref(objective), as_of)
        .map_err(|e| format!("the base run failed: {e}"))?[0];

    let mut rows: Vec<Row> = Vec::with_capacity(varies.len());
    for vary in varies {
        let at = |value: f64| -> Result<f64, String> {
            let mut table = base.clone();
            let keys: Vec<&str> = vary.key.split('.').collect();
            set_path(&mut table, &keys, toml::Value::Float(value))?;
            evaluate(&exe, &table, std::slice::from_ref(objective), as_of).map(|v| v[0])
        };
        let low = at(vary.low);
        let high = at(vary.high);
        rows.push(Row { vary, low, high });
    }
    // Widest swing first; rows whose runs failed go last, in the order given.
    rows.sort_by(|a, b| {
        b.swing()
            .unwrap_or(-1.0)
            .partial_cmp(&a.swing().unwrap_or(-1.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let text = if format == "json" {
        let mut s = serde_json::to_string_pretty(&to_json(app, objective, base_value, &rows))
            .map_err(|e| e.to_string())?;
        s.push('\n');
        s
    } else {
        to_text(app, objective, base_value, &rows, input.as_deref())
    };
    print!("{text}");
    Ok(ExitCode::SUCCESS)
}

fn fmt(v: f64) -> String {
    format!("{v:.4}")
}

/// The tornado as text, widest swing first.
pub fn to_text(
    app: &str,
    objective: &Objective,
    base: f64,
    rows: &[Row],
    input: Option<&Path>,
) -> String {
    let source = input.map_or("reference inputs".to_string(), |p| p.display().to_string());
    let goal = match objective.sense {
        tpt_civil_core::pareto::Sense::Min => "lower is better",
        tpt_civil_core::pareto::Sense::Max => "higher is better",
    };
    let mut s = format!(
        "TORNADO: {app} on {} (base {}; {goal}), from {source}\n",
        objective.path,
        fmt(base),
    );
    s.push_str("  input                low            high           swing\n");
    for r in rows {
        let cell = |v: &Result<f64, String>| match v {
            Ok(x) => format!("{:>14}", fmt(*x)),
            Err(_) => format!("{:>14}", "error"),
        };
        let swing = r.swing().map(fmt).unwrap_or_else(|| "n/a".into());
        s.push_str(&format!(
            "  {:<18} {} {} {:>14}\n",
            r.vary.key,
            cell(&r.low),
            cell(&r.high),
            swing
        ));
        for (label, v) in [("low", &r.low), ("high", &r.high)] {
            if let Err(e) = v {
                s.push_str(&format!("      {label} run failed: {e}\n"));
            }
        }
    }
    s.push_str(
        "\nThe swing is |high - low| of the objective. Inputs with failed runs have no swing.\n",
    );
    s
}

/// The tornado as JSON, for `civil diff` and other tools.
pub fn to_json(app: &str, objective: &Objective, base: f64, rows: &[Row]) -> Value {
    json!({
        "app": app,
        "objective": objective.path,
        "base": base,
        "rows": rows.iter().map(|r| json!({
            "vary": r.vary.key,
            "low_input": r.vary.low,
            "high_input": r.vary.high,
            "low": r.low.as_ref().ok(),
            "high": r.high.as_ref().ok(),
            "swing": r.swing(),
            "error": match (&r.low, &r.high) {
                (Err(e), _) | (_, Err(e)) => Some(e.clone()),
                _ => None,
            },
        })).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_vary_with_a_dotted_key() {
        let v = parse_vary("alignment.start_x_m:0:100").unwrap();
        assert_eq!(
            v,
            Vary {
                key: "alignment.start_x_m".into(),
                low: 0.0,
                high: 100.0
            }
        );
        assert!(parse_vary("height_m:1").is_err());
        assert!(parse_vary("height_m:a:2").is_err());
        assert!(parse_vary(".x:1:2").is_err());
    }

    #[test]
    fn swing_is_the_distance_when_both_runs_succeed() {
        let row = Row {
            vary: Vary {
                key: "h".into(),
                low: 1.0,
                high: 2.0,
            },
            low: Ok(10.0),
            high: Ok(14.5),
        };
        assert_eq!(row.swing(), Some(4.5));
        let failed = Row {
            low: Err("out of range".into()),
            ..row
        };
        assert_eq!(failed.swing(), None);
    }
}
