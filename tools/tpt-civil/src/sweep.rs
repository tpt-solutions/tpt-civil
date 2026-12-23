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

/// One varied input: a dotted TOML key and its range, evenly spaced over `steps` values.
#[derive(Debug, Clone, Copy)]
pub struct Axis<'a> {
    /// Dotted TOML key, e.g. `height_m` or `alignment.start_x_m`.
    pub vary: &'a str,
    pub from: f64,
    pub to: f64,
    pub steps: usize,
}

/// The settings for one sweep.
pub struct Sweep<'a> {
    pub app: &'a str,
    pub base_input: Option<&'a Path>,
    /// The first varied input (the rows of the table).
    pub first: Axis<'a>,
    /// An optional second varied input: every value of `first` is run with every value of this.
    pub second: Option<Axis<'a>>,
    pub objectives: &'a [Objective],
    pub as_of: Option<&'a str>,
}

/// The result of one run.
#[derive(Debug)]
pub struct Run {
    pub value: f64,
    /// The second input's value, when the sweep has one.
    pub value2: Option<f64>,
    /// One value per objective, or the reason the run failed.
    pub result: Result<Vec<f64>, String>,
    pub on_front: bool,
}

/// The value at step `i` of `axis`, evenly spaced from `from` to `to`.
pub fn spaced(axis: &Axis, i: usize) -> f64 {
    axis.from + (axis.to - axis.from) * i as f64 / (axis.steps - 1) as f64
}

/// Check the axes and objectives before any app is run.
fn check(sweep: &Sweep) -> Result<(), String> {
    let axes: Vec<&Axis> = std::iter::once(&sweep.first)
        .chain(sweep.second.as_ref())
        .collect();
    for axis in axes {
        if axis.steps < 2 {
            return Err("--steps must be at least 2".into());
        }
        if axis.vary.split('.').any(|k| k.is_empty()) {
            return Err(format!("--vary '{}' is not a dotted key", axis.vary));
        }
    }
    if sweep.objectives.is_empty() {
        return Err("give at least one --objective PATH:min|max".into());
    }
    Ok(())
}

/// Run the sweep. Returns one row per combination of values, in order, with the front marked.
pub fn run(sweep: &Sweep) -> Result<Vec<Run>, String> {
    check(sweep)?;
    let exe = app_exe(sweep.app)?;
    let base = load_base(sweep.base_input)?;
    let keys: Vec<&str> = sweep.first.vary.split('.').collect();
    let keys2: Option<Vec<&str>> = sweep.second.as_ref().map(|a| a.vary.split('.').collect());

    let mut runs = Vec::with_capacity(sweep.first.steps);
    for i in 0..sweep.first.steps {
        let value = spaced(&sweep.first, i);
        let inner: Vec<Option<f64>> = match &sweep.second {
            None => vec![None],
            Some(axis) => (0..axis.steps).map(|j| Some(spaced(axis, j))).collect(),
        };
        for value2 in inner {
            let mut table = base.clone();
            set_path(&mut table, &keys, toml::Value::Float(value))?;
            if let (Some(keys2), Some(v2)) = (&keys2, value2) {
                set_path(&mut table, keys2, toml::Value::Float(v2))?;
            }
            let result = evaluate(&exe, &table, sweep.objectives, sweep.as_of);
            runs.push(Run {
                value,
                value2,
                result,
                on_front: false,
            });
        }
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

/// The base input for a run: the `--input` file as a TOML table, or an empty table (the app's
/// reference values).
pub fn load_base(path: Option<&Path>) -> Result<toml::Table, String> {
    match path {
        Some(p) => {
            let text = std::fs::read_to_string(p)
                .map_err(|e| format!("cannot read {}: {e}", p.display()))?;
            toml::from_str(&text).map_err(|e| format!("{} is not valid TOML: {e}", p.display()))
        }
        None => Ok(toml::Table::new()),
    }
}

/// Run the app once on `table` (written to a temporary input file) and read the objectives from
/// its JSON output. A failed run gives the app's own first error line.
pub fn evaluate(
    exe: &Path,
    table: &toml::Table,
    objectives: &[Objective],
    as_of: Option<&str>,
) -> Result<Vec<f64>, String> {
    let report = run_json(exe, table, as_of)?;
    objectives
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

/// Run the app once on `table` and return its whole `--format json` output.
pub fn run_json(exe: &Path, table: &toml::Table, as_of: Option<&str>) -> Result<Value, String> {
    let text = toml::to_string(table).map_err(|e| e.to_string())?;
    let tmp = std::env::temp_dir().join(format!(
        "civil-run-{}-{}.toml",
        std::process::id(),
        fnv(&text)
    ));
    std::fs::write(&tmp, text).map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
    let mut cmd = Command::new(exe);
    cmd.arg("--input").arg(&tmp).args(["--format", "json"]);
    if let Some(d) = as_of {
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
    serde_json::from_slice(&output.stdout).map_err(|e| format!("output is not JSON: {e}"))
}

/// A short hash of `text`, so that concurrent runs use different temporary file names.
fn fnv(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

/// Set `keys` (nested tables, last key is the value) in `table`, creating tables as needed.
pub fn set_path(table: &mut toml::Table, keys: &[&str], value: toml::Value) -> Result<(), String> {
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
pub fn app_exe(app: &str) -> Result<PathBuf, String> {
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

/// Render the sweep as text: one line per run, the front marked with `*`.
pub fn to_text(sweep: &Sweep, runs: &[Run]) -> String {
    let mut s = format!(
        "SWEEP: {} varying {} from {} to {} in {} steps",
        sweep.app, sweep.first.vary, sweep.first.from, sweep.first.to, sweep.first.steps
    );
    if let Some(axis) = &sweep.second {
        s.push_str(&format!(
            " by {} from {} to {} in {} steps",
            axis.vary, axis.from, axis.to, axis.steps
        ));
    }
    s.push('\n');
    s.push_str("  value");
    if let Some(axis) = &sweep.second {
        s.push_str(&format!("  {:>8}", axis.vary));
    }
    for o in sweep.objectives {
        let sense = match o.sense {
            Sense::Min => "min",
            Sense::Max => "max",
        };
        s.push_str(&format!("  {} ({sense})", o.path));
    }
    s.push_str("  front\n");
    for r in runs {
        let second = r
            .value2
            .map(|v| format!("  {:>8}", fmt(v)))
            .unwrap_or_default();
        match &r.result {
            Ok(values) => {
                s.push_str(&format!("  {:>8}{second}", fmt(r.value)));
                for v in values {
                    s.push_str(&format!("  {:>16}", fmt(*v)));
                }
                s.push_str(if r.on_front { "  *\n" } else { "\n" });
            }
            Err(e) => s.push_str(&format!("  {:>8}{second}  error: {e}\n", fmt(r.value))),
        }
    }
    let feasible = runs.iter().filter(|r| r.result.is_ok()).count();
    let front = runs.iter().filter(|r| r.on_front).count();
    s.push_str(&format!(
        "\nPareto set: {front} of {feasible} feasible run(s); * marks the set. {} run(s) failed.\n",
        runs.len() - feasible
    ));
    s
}

/// The sweep as JSON, for `civil diff` and other tools.
pub fn to_json(sweep: &Sweep, runs: &[Run]) -> Value {
    json!({
        "app": sweep.app,
        "vary": sweep.first.vary,
        "second": sweep.second.as_ref().map(|a| json!({"vary": a.vary, "from": a.from, "to": a.to, "steps": a.steps})),
        "objectives": sweep.objectives.iter().map(|o| json!({
            "path": o.path,
            "sense": match o.sense { Sense::Min => "min", Sense::Max => "max" },
        })).collect::<Vec<_>>(),
        "runs": runs.iter().map(|r| {
            let mut run = match &r.result {
                Ok(values) => json!({"value": r.value, "objectives": values, "front": r.on_front}),
                Err(e) => json!({"value": r.value, "error": e, "front": false}),
            };
            if let (Some(v2), Value::Object(map)) = (r.value2, &mut run) {
                map.insert("value2".into(), json!(v2));
            }
            run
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
