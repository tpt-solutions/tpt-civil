//! civil: helpers for tpt-civil users (TODO.md, review follow-ups).
//!
//!   civil profile check my-region.toml [--app retaining-wall] [--as-of DATE] [--strict]
//!   civil new APP [--out FILE]
//!   civil init-region --region AU --currency AUD --tax-label "ex GST" [--app road] --out FILE
//!   civil sweep --app APP --vary KEY --from A --to B --steps N --objective PATH:min --objective PATH:max [--input FILE]
//!   civil apps

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

mod corridor;
mod project;
mod status;
mod sweep;
mod tornado;

use tpt_civil_cli::{read_text, write_output};
use tpt_civil_output::json_diff;
use tpt_civil_standards::{Date, StandardsSet};

/// Each app's shipped profiles, read at build time so this tool needs no app code.
struct AppProfiles {
    name: &'static str,
    reference: &'static str,
    generic: &'static str,
    /// Starter input file for `civil new`.
    template: &'static str,
}

const APPS: [AppProfiles; 9] = [
    AppProfiles {
        name: "retaining-wall",
        reference: include_str!("../../../apps/tpt-civil-retaining-wall/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-retaining-wall/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-retaining-wall/data/input-template.toml"),
    },
    AppProfiles {
        name: "road",
        reference: include_str!("../../../apps/tpt-civil-road/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-road/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-road/data/input-template.toml"),
    },
    AppProfiles {
        name: "bridge",
        reference: include_str!("../../../apps/tpt-civil-bridge/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-bridge/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-bridge/data/input-template.toml"),
    },
    AppProfiles {
        name: "drainage",
        reference: include_str!("../../../apps/tpt-civil-drainage/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-drainage/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-drainage/data/input-template.toml"),
    },
    AppProfiles {
        name: "water-supply",
        reference: include_str!("../../../apps/tpt-civil-water-supply/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-water-supply/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-water-supply/data/input-template.toml"),
    },
    AppProfiles {
        name: "dam-culvert",
        reference: include_str!("../../../apps/tpt-civil-dam-culvert/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-dam-culvert/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-dam-culvert/data/input-template.toml"),
    },
    AppProfiles {
        name: "tunnel",
        reference: include_str!("../../../apps/tpt-civil-tunnel/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-tunnel/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-tunnel/data/input-template.toml"),
    },
    AppProfiles {
        name: "airfield",
        reference: include_str!("../../../apps/tpt-civil-airfield/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-airfield/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-airfield/data/input-template.toml"),
    },
    AppProfiles {
        name: "port",
        reference: include_str!("../../../apps/tpt-civil-port/data/reference-nz.toml"),
        generic: include_str!("../../../apps/tpt-civil-port/data/generic-si.toml"),
        template: include_str!("../../../apps/tpt-civil-port/data/input-template.toml"),
    },
];

const USAGE: &str = "\
civil: helpers for tpt-civil

USAGE:
  civil profile check FILE [--app NAME] [--as-of DATE] [--strict]
      Check a region profile: required keys, provenance, review dates.
      --app    check against one app's keys (default: every app's keys, for a profile
               that covers all apps; a single-app profile needs --app)
      --as-of  the date to measure review age from (default: today, UTC)
      --strict treat warnings as failures. A value with a review date over 12 months old is an
               error; a value with no review date is a warning (not yet reviewed)
  civil profile status FILE [--app NAME] [--as-of DATE]
      Each value with its state (reviewed, not reviewed, over 12 months, placeholder), review
      date, owner and source. Always exits 0; use profile check to fail a build.
  civil new APP [--out FILE]
      Print a starter input file for an app (its --input FILE format). See civil apps.
  civil init-region --region CODE --currency ISO --tax-label TEXT [--app NAME] --out FILE
      Write a region profile from the generic one, with [meta] set and an owner field on every
      value. Then fill in every value, and list the values still to fill in.
  civil run APP [ARGS...]
      Run an app's binary (built with cargo build -p tpt-civil-APP) with ARGS, so you need only
      the one civil command.
  civil diff A.json B.json
      List what changed between two saved runs (any app's --format json): changed,
      added and removed values, with their paths.
  civil sweep --app APP --vary KEY --from A --to B --steps N --objective PATH:min|max ...
          [--vary2 KEY --from2 A --to2 B --steps2 N] [--input FILE] [--format text|json]
          [--as-of DATE]
      Run APP (built with cargo build -p APP) for N values of one scalar input, evenly spaced
      from A to B, and list the Pareto set over the objectives. With --vary2 every value is also
      run at every value of a second input (a grid). KEY is a dotted TOML key (height_m, or
      alignment.start_x_m). PATH is a JSON path in the app's --format json output (boq.total).
      Give --objective at least once; repeat it for more objectives.
  civil tornado --app APP --vary KEY:LOW:HIGH ... --objective PATH:min|max [--input FILE]
          [--format text|json] [--as-of DATE]
      For each input, run the app at its low and high value (the rest at the base) and rank the
      inputs by how far the objective moves. Give --vary at least once.
  civil corridor FILE [--format text|json] [--as-of DATE]
      Run several apps as one corridor (see the corridor file format in corridor.rs), total their
      BOQs, and list the chainage overlaps between components.
  civil project wrap INPUT.toml --app APP --title TEXT [--out FILE]
      Turn an app's TOML input into a project file (JSON).
  civil project check FILE
      Check a project file's envelope (schema, version, app, title, inputs).
  civil project run FILE [app flags, e.g. --format json --out FILE --as-of DATE]
      Run the project's app on its inputs.
  civil apps
      List the apps that have profiles.

Exit status: 0 ok, 1 the check found problems (or diff found changes, or a corridor run failed),
2 bad usage or unreadable file.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        [] | ["-h"] | ["--help"] => {
            println!("{USAGE}");
            Ok(ExitCode::SUCCESS)
        }
        ["diff", rest @ ..] => run_diff(&owned(rest)),
        ["apps"] => {
            for app in &APPS {
                println!("{}", app.name);
            }
            Ok(ExitCode::SUCCESS)
        }
        ["profile", "check", rest @ ..] => profile_check(&owned(rest)),
        ["profile", "status", rest @ ..] => status::run(&owned(rest)),
        ["run", app, rest @ ..] => run_app(app, &owned(rest)),
        ["tornado", rest @ ..] => tornado::run(&owned(rest)),
        ["corridor", rest @ ..] => corridor::run(&owned(rest)),
        ["project", rest @ ..] => project::run(&owned(rest)),
        ["new", app, rest @ ..] => new_input(app, &owned(rest)),
        ["init-region", rest @ ..] => init_region(&owned(rest)),
        ["sweep", rest @ ..] => run_sweep(&owned(rest)),
        _ => Err("unknown command; see civil --help".into()),
    }
}

fn owned(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}

/// Read `--name VALUE` pairs and bare `--switch` flags from `args`.
struct Flags {
    values: Vec<(String, String)>,
    switches: Vec<String>,
    positional: Vec<String>,
}

fn flags(args: &[String], takes_value: &[&str], switches: &[&str]) -> Result<Flags, String> {
    let mut f = Flags {
        values: vec![],
        switches: vec![],
        positional: vec![],
    };
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if switches.contains(&a.as_str()) {
            f.switches.push(a.clone());
        } else if takes_value.contains(&a.as_str()) {
            i += 1;
            let v = args
                .get(i)
                .ok_or_else(|| format!("{a} needs a value"))?
                .clone();
            f.values.push((a.clone(), v));
        } else if a.starts_with("--") {
            return Err(format!("unknown option '{a}'; see civil --help"));
        } else {
            f.positional.push(a.clone());
        }
        i += 1;
    }
    Ok(f)
}

impl Flags {
    fn value(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
    fn has(&self, name: &str) -> bool {
        self.switches.iter().any(|s| s == name)
    }
}

fn app_profiles(name: Option<&str>) -> Result<Vec<&'static AppProfiles>, String> {
    match name {
        None => Ok(APPS.iter().collect()),
        Some(n) => APPS
            .iter()
            .find(|a| a.name == n)
            .map(|a| vec![a])
            .ok_or_else(|| format!("unknown app '{n}'; see civil apps")),
    }
}

/// The keys an app reads from a profile (from its bundled reference profile).
fn app_keys(app: &str) -> Result<BTreeSet<String>, String> {
    let profile = app_profiles(Some(app))?[0];
    let reference = StandardsSet::from_toml_str(profile.reference)
        .map_err(|e| format!("bundled profile for {app}: {e}"))?;
    Ok(reference.values.keys().cloned().collect())
}

/// `civil run APP ARGS`: run the app's binary with ARGS, passing its exit status back.
fn run_app(app: &str, args: &[String]) -> Result<ExitCode, String> {
    app_profiles(Some(app))?;
    let exe = sweep::app_exe(app)?;
    let status = Command::new(&exe)
        .args(args)
        .status()
        .map_err(|e| format!("cannot run {}: {e}", exe.display()))?;
    Ok(ExitCode::from(
        status.code().unwrap_or(2).clamp(0, 255) as u8
    ))
}

fn profile_check(args: &[String]) -> Result<ExitCode, String> {
    // `profile check FILE ...` arrives here with "check" already removed.
    let f = flags(args, &["--app", "--as-of"], &["--strict"])?;
    let [file] = f.positional.as_slice() else {
        return Err("profile check needs one FILE".into());
    };
    let as_of = match f.value("--as-of") {
        Some(s) => Date::parse(s).map_err(|e| e.to_string())?,
        None => Date::today_utc(),
    };
    let apps = app_profiles(f.value("--app"))?;
    let text = read_text(Path::new(file))?;
    let profile = match StandardsSet::from_toml_str(&text) {
        Ok(p) => p,
        Err(e) => {
            println!("error: {e}");
            println!("\nThe profile did not load, so no further checks ran.");
            return Ok(ExitCode::from(1));
        }
    };

    let mut errors = 0;
    let mut warnings = 0;
    let mut notes = 0;
    let mut report = |level: &str, msg: String| {
        println!("{level}: {msg}");
        match level {
            "error" => errors += 1,
            "warning" => warnings += 1,
            _ => notes += 1,
        }
    };

    // Keys that the chosen apps read, and which apps read each one.
    let mut needed: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
    for app in &apps {
        let reference = StandardsSet::from_toml_str(app.reference)
            .map_err(|e| format!("bundled profile for {}: {e}", app.name))?;
        for key in reference.values.keys() {
            needed.entry(key.clone()).or_default().push(app.name);
        }
    }
    for (key, users) in &needed {
        if !profile.values.contains_key(key) {
            report(
                "error",
                format!("missing value '{key}' (used by {})", users.join(", ")),
            );
        }
    }
    if f.value("--app").is_some() {
        for key in profile.values.keys() {
            if !needed.contains_key(key) {
                report("info", format!("value '{key}' is not read by this app"));
            }
        }
    }

    for (key, p) in &profile.values {
        if p.source.trim().is_empty() {
            report("error", format!("'{key}' has no source"));
        }
        if p.clause.trim().is_empty() {
            report("warning", format!("'{key}' has no clause"));
        }
        if p.source == "project assumption" || p.clause.to_lowercase().contains("placeholder") {
            report(
                "info",
                format!("'{key}' is a placeholder or project assumption"),
            );
        }
        if p.date_checked.is_empty() {
            report(
                "warning",
                format!("'{key}' has not been reviewed (date_checked is empty)"),
            );
        } else if let Ok(checked) = Date::parse(&p.date_checked) {
            if checked.add_months(12) < as_of {
                report(
                    "error",
                    format!(
                        "'{key}' was last checked {} (over 12 months before {as_of})",
                        p.date_checked
                    ),
                );
            }
        }
    }

    println!(
        "\n{errors} error(s), {warnings} warning(s), {notes} note(s) for {} app(s)",
        apps.len()
    );
    let failed = errors > 0 || (f.has("--strict") && warnings > 0);
    Ok(if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn new_input(app: &str, args: &[String]) -> Result<ExitCode, String> {
    let app = app_profiles(Some(app))?[0];
    let f = flags(args, &["--out"], &[])?;
    if !f.positional.is_empty() {
        return Err("civil new takes no positional arguments".into());
    }
    let out: Option<PathBuf> = f.value("--out").map(PathBuf::from);
    if let Some(path) = &out {
        if path.exists() {
            return Err(format!(
                "{} already exists; choose another name",
                path.display()
            ));
        }
    }
    write_output(app.template.as_bytes(), out.as_deref())?;
    Ok(ExitCode::SUCCESS)
}

fn init_region(args: &[String]) -> Result<ExitCode, String> {
    let f = flags(
        args,
        &["--region", "--currency", "--tax-label", "--app", "--out"],
        &[],
    )?;
    let region = f
        .value("--region")
        .ok_or("init-region needs --region CODE")?;
    let currency = f
        .value("--currency")
        .ok_or("init-region needs --currency ISO")?;
    let out = PathBuf::from(f.value("--out").ok_or("init-region needs --out FILE")?);
    let app = app_profiles(Some(f.value("--app").unwrap_or("retaining-wall")))?[0];
    if out.exists() {
        return Err(format!(
            "{} already exists; choose another name",
            out.display()
        ));
    }
    let tax = f.value("--tax-label").ok_or(
        "init-region needs --tax-label TEXT (the label printed on prices, e.g. \"ex VAT\")",
    )?;
    let mut text = String::new();
    let mut has_tax_line = false;
    for line in app.generic.lines() {
        let line = if line.starts_with("region = ") {
            format!("region = \"{region}\"")
        } else if line.starts_with("currency = ") {
            format!("currency = \"{currency}\"")
        } else if line.starts_with("tax_label = ") {
            has_tax_line = true;
            format!("tax_label = \"{tax}\"")
        } else {
            line.to_string()
        };
        text.push_str(&line);
        text.push('\n');
        if line.starts_with("[values.") {
            // Each value gets an owner field, so the region's work can be split and tracked.
            text.push_str("owner = \"\"\n");
        }
    }
    if !has_tax_line {
        text = text.replacen(
            &format!("currency = \"{currency}\"\n"),
            &format!("currency = \"{currency}\"\ntax_label = \"{tax}\"\n"),
            1,
        );
    }
    // Check the result loads, so a bad --region or --currency is caught now.
    StandardsSet::from_toml_str(&text).map_err(|e| e.to_string())?;
    write_output(text.as_bytes(), Some(&out))?;
    let set = StandardsSet::from_toml_str(&text).map_err(|e| e.to_string())?;
    println!("wrote {}", out.display());
    println!(
        "values still to fill in (each needs a value, a source, a clause, a review date and an owner):"
    );
    for key in set.values.keys() {
        println!("  {key}  owner: (unassigned)");
    }
    println!(
        "\nNext: replace each value with one from a dated source, set owner, then run:\n  civil profile status {} --app {}\n  civil profile check {} --app {}",
        out.display(),
        app.name,
        out.display(),
        app.name
    );
    Ok(ExitCode::SUCCESS)
}

fn run_sweep(args: &[String]) -> Result<ExitCode, String> {
    let f = flags(
        args,
        &[
            "--app",
            "--input",
            "--vary",
            "--from",
            "--to",
            "--steps",
            "--vary2",
            "--from2",
            "--to2",
            "--steps2",
            "--objective",
            "--as-of",
            "--format",
        ],
        &[],
    )?;
    if let Some(extra) = f.positional.first() {
        return Err(format!("unexpected argument '{extra}'"));
    }
    let app = f.value("--app").ok_or("sweep needs --app APP")?;
    app_profiles(Some(app))?;
    let first = axis(&f, "", "--vary", "--from", "--to", "--steps")?
        .ok_or("sweep needs --vary KEY, --from A, --to B and --steps N")?;
    let second = axis(&f, "2", "--vary2", "--from2", "--to2", "--steps2")?;
    let objectives = f
        .values
        .iter()
        .filter(|(n, _)| n == "--objective")
        .map(|(_, v)| sweep::Objective::parse(v))
        .collect::<Result<Vec<_>, _>>()?;
    let format = f.value("--format").unwrap_or("text");
    if format != "text" && format != "json" {
        return Err(format!("--format must be text or json, not '{format}'"));
    }
    let as_of = f.value("--as-of");
    if let Some(d) = as_of {
        Date::parse(d).map_err(|e| e.to_string())?;
    }
    let input = f.value("--input").map(PathBuf::from);
    let spec = sweep::Sweep {
        app,
        base_input: input.as_deref(),
        first,
        second,
        objectives: &objectives,
        as_of,
    };
    let runs = sweep::run(&spec)?;
    let text = if format == "json" {
        let mut s = serde_json::to_string_pretty(&sweep::to_json(&spec, &runs))
            .map_err(|e| e.to_string())?;
        s.push('\n');
        s
    } else {
        sweep::to_text(&spec, &runs)
    };
    print!("{text}");
    Ok(ExitCode::SUCCESS)
}

/// One sweep axis from its flags. `suffix` is "" for the first axis and "2" for the second. The
/// second axis is optional: if none of its flags is given it is None; if only some are, that is
/// an error.
fn axis<'a>(
    f: &'a Flags,
    suffix: &str,
    vary: &str,
    from: &str,
    to: &str,
    steps: &str,
) -> Result<Option<sweep::Axis<'a>>, String> {
    let names = [vary, from, to, steps];
    let given = names.iter().filter(|n| f.value(n).is_some()).count();
    if given == 0 {
        return Ok(None);
    }
    if given < names.len() {
        let missing: Vec<&str> = names
            .iter()
            .copied()
            .filter(|n| f.value(n).is_none())
            .collect();
        return Err(format!(
            "sweep axis {suffix:?} needs {}",
            missing.join(", ")
        ));
    }
    let num = |name: &str| -> Result<f64, String> {
        let v = f.value(name).ok_or(format!("sweep needs {name} N"))?;
        v.parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or(format!("{name} must be a number, not '{v}'"))
    };
    let steps_text = f.value(steps).ok_or("sweep needs steps")?;
    let steps = steps_text
        .parse::<usize>()
        .map_err(|_| format!("{steps} must be a whole number"))?;
    Ok(Some(sweep::Axis {
        vary: f.value(vary).ok_or("sweep needs the vary key")?,
        from: num(from)?,
        to: num(to)?,
        steps,
    }))
}

fn run_diff(args: &[String]) -> Result<ExitCode, String> {
    let f = flags(args, &[], &[])?;
    let [a, b] = f.positional.as_slice() else {
        return Err("diff needs two files: civil diff A.json B.json".into());
    };
    let load = |path: &str| -> Result<serde_json::Value, String> {
        let text = read_text(Path::new(path))?;
        serde_json::from_str(&text).map_err(|e| format!("{path} is not JSON: {e}"))
    };
    let changes = json_diff::diff(&load(a)?, &load(b)?);
    for c in &changes {
        println!("{c}");
    }
    println!("\n{} change(s) between {a} and {b}", changes.len());
    Ok(if changes.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
