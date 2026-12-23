//! `civil sweep`: vary one scalar input over a range, run the app for each value, and list the
//! Pareto set over the objectives given.
//!
//! The app is run as a separate program (the binary built next to `civil`), once per value, with
//! `--input` pointing at a temporary copy of the base input file with the one value changed. Each
//! run's `--format json` output is read; objectives are looked up by JSON path (for example
//! `boq.total`). A run that fails (for example a value out of range) is listed as an error and
//! left out of the Pareto set.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};
use tpt_civil_core::pareto::{pareto_front, Sense};

/// One objective: a JSON path into the app's output, and whether lower or higher is better.
#[derive(Debug, Clone)]
pub struct Objective {
    pub path: String,
    pub sense: Sense,
}

impl Objective {
    /// Parse `PATH:min` or `PATH:max`.
    pub fn parse(s: &str) -> Result<Self, String> {
        let (path, sense) = s
            .rsplit_once(':')
            .ok_or_else(|| format!("objective '{s}' needs PATH:min or PATH:max"))?;
        let sense = match sense {
            "min" => Sense::Min,
            "max" => Sense::Max,
            other => return Err(format!("objective sense must be min or max, not '{other}'")),
        };
        if path.is_empty() {
            return Err(format!("objective '{s}' has an empty path"));
        }
        Ok(Self {
            path: path.to_string(),
            sense,
        })
    }
}

/// The settings for one sweep.
pub struct Sweep<'a> {
    pub app: &'a str,
    pub base_input: Option<&'a Path>,
    /// Dotted TOML key, e.g. `height_m` or `alignment.start_x_m`.
    pub vary: &'a str,
    pub from: f64,
    pub to: f64,
    pub steps: usize,
    pub objectives: &'a [Objective],
    pub as_of: Option<&'a str>,
}

/// The result of one run.
#[derive(Debug)]
pub struct Run {
    pub value: f64,
    /// One value per objective, or the reason the run failed.
    pub result: Result<Vec<f64>, String>,
    pub on_front: bool,
}

/// Run the sweep. Returns one row per value, in order, with the front marked.
pub fn run(sweep: &Sweep) -> Result<Vec<Run>, String> {
    if sweep.steps < 2 {
        return Err("--steps must be at least 2".into());
    }
    if sweep.objectives.is_empty() {
        return Err("give at least one --objective PATH:min|max".into());
    }
    let keys: Vec<&str> = sweep.vary.split('.').collect();
    if keys.iter().any(|k| k.is_empty()) {
        return Err(format!("--vary '{}' is not a dotted key", sweep.vary));
    }
    let exe = app_exe(sweep.app)?;
    let base: toml::Table = match sweep.base_input {
        Some(p) => {
            let text = std::fs::read_to_string(p)
                .map_err(|e| format!("cannot read {}: {e}", p.display()))?;
            toml::from_str(&text).map_err(|e| format!("{} is not valid TOML: {e}", p.display()))?
        }
        None => toml::Table::new(),
    };

    let mut runs = Vec::with_capacity(sweep.steps);
    for i in 0..sweep.steps {
        let value = sweep.from + (sweep.to - sweep.from) * i as f64 / (sweep.steps - 1) as f64;
        let result = run_one(&exe, &base, &keys, value, sweep);
        runs.push(Run {
            value,
            result,
            on_front: false,
        });
    }

    // Pareto over the feasible runs only.
    let feasible: Vec<usize> = (0..runs.len())
        .filter(|&i| runs[i].result.is_ok())
        .collect();
    let points: Vec<Vec<f64>> = feasible
        .iter()
        .filter_map(|&i| runs[i].result.clone().ok())
        .collect();
    let senses: Vec<Sense> = sweep.objectives.iter().map(|o| o.sense).collect();
    if !points.is_empty() {
        let front = pareto_front(&points, &senses).map_err(|e| e.to_string())?;
        for (&i, on) in feasible.iter().zip(front) {
            runs[i].on_front = on;
        }
    }
    Ok(runs)
}

fn run_one(
    exe: &Path,
    base: &toml::Table,
    keys: &[&str],
    value: f64,
    sweep: &Sweep,
) -> Result<Vec<f64>, String> {
    let mut table = base.clone();
    set_path(&mut table, keys, toml::Value::Float(value))?;
    let text = toml::to_string(&table).map_err(|e| e.to_string())?;

    let tmp = std::env::temp_dir().join(format!(
        "civil-sweep-{}-{}.toml",
        std::process::id(),
        value.to_bits()
    ));
    std::fs::write(&tmp, text).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    let mut cmd = Command::new(exe);
    cmd.arg("--input").arg(&tmp).args(["--format", "json"]);
    if let Some(d) = sweep.as_of {
        cmd.args(["--as-of", d]);
    }
    let output = cmd.output();
    let _ = std::fs::remove_file(&tmp);
    let output = output.map_err(|e| format!("cannot run {}: {e}", exe.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first = stderr.lines().next().unwrap_or("run failed").trim();
        // The app's own message starts with "error: "; the table already says it is an error.
        return Err(first.strip_prefix("error: ").unwrap_or(first).to_string());
    }
    let report: Value =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("output is not JSON: {e}"))?;
    sweep
        .objectives
        .iter()
        .map(|o| {
            let pointer = format!("/{}", o.path.replace('.', "/"));
            report
                .pointer(&pointer)
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("no number at '{}' in the output", o.path))
        })
        .collect()
}

/// Set `keys` (nested tables, last key is the value) in `table`, creating tables as needed.
fn set_path(table: &mut toml::Table, keys: &[&str], value: toml::Value) -> Result<(), String> {
    match keys {
        [] => Err("empty key".into()),
        [last] => {
            table.insert(last.to_string(), value);
            Ok(())
        }
        [first, rest @ ..] => {
            let entry = table
                .entry(first.to_string())
                .or_insert_with(|| toml::Value::Table(toml::Table::new()));
            match entry {
                toml::Value::Table(inner) => set_path(inner, rest, value),
                _ => Err(format!("'{first}' in the input is not a table")),
            }
        }
    }
}

/// The app's binary, expected next to the `civil` binary (as `cargo build` puts them).
fn app_exe(app: &str) -> Result<PathBuf, String> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = me
        .parent()
        .ok_or("cannot find the directory of the civil binary")?;
    let exe = dir.join(format!("{app}{}", std::env::consts::EXE_SUFFIX));
    if exe.exists() {
        Ok(exe)
    } else {
        Err(format!(
            "{} not found; build it first: cargo build -p tpt-civil-{app}",
            exe.display()
        ))
    }
}

/// Render the sweep as text: one line per value, the front marked with `*`.
pub fn to_text(sweep: &Sweep, runs: &[Run]) -> String {
    let mut s = format!(
        "SWEEP: {} varying {} from {} to {} in {} steps\n",
        sweep.app, sweep.vary, sweep.from, sweep.to, sweep.steps
    );
    s.push_str("  value");
    for o in sweep.objectives {
        let sense = match o.sense {
            Sense::Min => "min",
            Sense::Max => "max",
        };
        s.push_str(&format!("  {} ({sense})", o.path));
    }
    s.push_str("  front\n");
    for r in runs {
        match &r.result {
            Ok(values) => {
                s.push_str(&format!("  {:>8}", fmt(r.value)));
                for v in values {
                    s.push_str(&format!("  {:>16}", fmt(*v)));
                }
                s.push_str(if r.on_front { "  *\n" } else { "\n" });
            }
            Err(e) => s.push_str(&format!("  {:>8}  error: {e}\n", fmt(r.value))),
        }
    }
    let feasible = runs.iter().filter(|r| r.result.is_ok()).count();
    let front = runs.iter().filter(|r| r.on_front).count();
    s.push_str(&format!(
        "\nPareto set: {front} of {feasible} feasible value(s); * marks the set. {} run(s) failed.\n",
        runs.len() - feasible
    ));
    s
}

/// The sweep as JSON, for `civil diff` and other tools.
pub fn to_json(sweep: &Sweep, runs: &[Run]) -> Value {
    json!({
        "app": sweep.app,
        "vary": sweep.vary,
        "objectives": sweep.objectives.iter().map(|o| json!({
            "path": o.path,
            "sense": match o.sense { Sense::Min => "min", Sense::Max => "max" },
        })).collect::<Vec<_>>(),
        "runs": runs.iter().map(|r| match &r.result {
            Ok(values) => json!({"value": r.value, "objectives": values, "front": r.on_front}),
            Err(e) => json!({"value": r.value, "error": e, "front": false}),
        }).collect::<Vec<_>>(),
    })
}

fn fmt(v: f64) -> String {
    format!("{v:.4}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn objective_parses_path_and_sense() {
        let o = Objective::parse("boq.total:min").unwrap();
        assert_eq!(o.path, "boq.total");
        assert_eq!(o.sense, Sense::Min);
        assert_eq!(Objective::parse("a.b:max").unwrap().sense, Sense::Max);
    }

    #[test]
    fn objective_rejects_bad_input() {
        assert!(Objective::parse("boq.total").is_err());
        assert!(Objective::parse("boq.total:least").is_err());
        assert!(Objective::parse(":min").is_err());
    }

    #[test]
    fn set_path_creates_nested_tables() {
        let mut t = toml::Table::new();
        set_path(&mut t, &["alignment", "start_x_m"], toml::Value::Float(5.0)).unwrap();
        let x = t["alignment"]["start_x_m"].as_float().unwrap();
        assert_eq!(x, 5.0);
    }

    #[test]
    fn set_path_rejects_a_scalar_in_the_way() {
        let mut t = toml::Table::new();
        t.insert("height_m".into(), toml::Value::Float(3.0));
        assert!(set_path(&mut t, &["height_m", "x"], toml::Value::Float(1.0)).is_err());
    }

    #[test]
    fn front_marks_only_non_dominated_runs() {
        // Two objectives, both minimised: (1,5) and (5,1) are on the front; (6,6) is dominated.
        let senses = [Sense::Min, Sense::Min];
        let front =
            pareto_front(&[vec![1.0, 5.0], vec![5.0, 1.0], vec![6.0, 6.0]], &senses).unwrap();
        assert_eq!(front, vec![true, true, false]);
    }
}
