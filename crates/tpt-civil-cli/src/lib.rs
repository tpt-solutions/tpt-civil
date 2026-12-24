//! Shared command-line handling for the apps (TODO.md, review follow-ups).
//!
//! Every app accepts the same common flags:
//!
//! - `--format FMT`     output format; each app lists its own in `--help`
//! - `--out FILE`       write to FILE instead of stdout
//! - `--standards FILE` region profile (default: the app's reference profile)
//! - `--input FILE`     inputs from a TOML file (apps that support it; flags override it)
//! - `--as-of DATE`     the report's "today", `YYYY-MM-DD` (default: today, UTC). Fixing it makes
//!   a report reproducible, and sets the date the stale-rate warnings are measured from.
//! - `-h`, `--help`     show help
//!
//! [`split`] takes those flags out and returns everything else, in order, for the app to parse.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use sha2::{Digest, Sha256};
use tpt_civil_standards::Date;

/// Error if the app received arguments it does not take.
pub fn reject_extra(rest: &[String]) -> Result<(), String> {
    match rest.first() {
        None => Ok(()),
        Some(arg) => Err(format!("unknown option '{arg}'; see --help")),
    }
}

/// Pretty JSON with a trailing newline, as bytes.
pub fn json_bytes(value: &serde_json::Value) -> Result<Vec<u8>, String> {
    let mut s = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    s.push('\n');
    Ok(s.into_bytes())
}

/// The shared part of every app's `--help`.
pub const COMMON_USAGE: &str = "\
COMMON OPTIONS:
  --format FMT       output format (see the app's list above)
  --out FILE         write to FILE instead of stdout
  --standards FILE   region profile to price and check against (default: the reference profile)
  --as-of DATE       report date, YYYY-MM-DD (default: today, UTC). Fix it for reproducible output
  --explain          list the standards values used, with their sources, and the formulas
                     behind the derived numbers, on stderr
  -h, --help         show this help";

/// The common flags, plus the app's own arguments in their original order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Common {
    pub format: Option<String>,
    pub out: Option<PathBuf>,
    pub standards: Option<PathBuf>,
    pub input: Option<PathBuf>,
    pub as_of: Option<Date>,
    /// `--explain`: write the standards values and formulas the run used to stderr.
    pub explain: bool,
    /// Arguments the app must parse itself. A flag's value stays with the flag.
    pub rest: Vec<String>,
}

/// Result of splitting the command line.
#[derive(Debug, PartialEq)]
pub enum Parsed {
    Help,
    Run(Common),
}

impl Common {
    /// The report date: `--as-of` if given, otherwise today (UTC).
    pub fn as_of(&self) -> Date {
        self.as_of.unwrap_or_else(Date::today_utc)
    }

    /// The format, or `default` when `--format` was not given.
    pub fn format_or<'a>(&'a self, default: &'a str) -> &'a str {
        self.format.as_deref().unwrap_or(default)
    }
}

/// Split the common flags from the app's own arguments. `-h`/`--help` anywhere returns [`Parsed::Help`].
pub fn split(args: &[String]) -> Result<Parsed, String> {
    let mut c = Common::default();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "-h" || arg == "--help" {
            return Ok(Parsed::Help);
        }
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (arg, None),
        };
        if name == "--explain" {
            c.explain = true;
            i += 1;
            continue;
        }
        if !matches!(
            name,
            "--format" | "--out" | "--standards" | "--input" | "--as-of"
        ) {
            c.rest.push(args[i].clone());
            // Keep a value after a separate `--flag value` with its flag for the app to read.
            if inline.is_none() && name.starts_with("--") {
                if let Some(next) = args.get(i + 1).filter(|n| !n.starts_with("--")) {
                    c.rest.push(next.clone());
                    i += 1;
                }
            }
            i += 1;
            continue;
        }
        let value = match inline {
            Some(v) => v,
            None => {
                i += 1;
                args.get(i)
                    .cloned()
                    .ok_or_else(|| format!("{name} needs a value"))?
            }
        };
        match name {
            "--format" => c.format = Some(value),
            "--out" => c.out = Some(PathBuf::from(value)),
            "--standards" => c.standards = Some(PathBuf::from(value)),
            "--input" => c.input = Some(PathBuf::from(value)),
            "--as-of" => {
                c.as_of = Some(
                    Date::parse(&value)
                        .map_err(|_| format!("--as-of must be YYYY-MM-DD; got '{value}'"))?,
                )
            }
            _ => unreachable!("name was checked above"),
        }
        i += 1;
    }
    Ok(Parsed::Run(c))
}

/// The design basis of one run: a SHA-256 over everything that decides the report. That is the
/// app, the tool version, the report date, the app's own flags, the `--input` file (or
/// "reference"), and the standards in use (the `--standards` file, or the app's bundled profile
/// `default_standards`). The same basis means the same report. Stamped on every text and JSON
/// report by [`text_with_basis`] and [`json_with_basis`].
pub fn design_basis(app: &str, common: &Common, default_standards: &str) -> Result<String, String> {
    let mut h = Sha256::new();
    feed(&mut h, "app", app.as_bytes());
    feed(&mut h, "tool", env!("CARGO_PKG_VERSION").as_bytes());
    feed(&mut h, "as-of", common.as_of().to_string().as_bytes());
    feed(&mut h, "args", common.rest.join("\n").as_bytes());
    // Line endings are not content: a CRLF copy of a file (a Windows checkout) and its LF original
    // must give the same basis, or the same report would carry two different stamps.
    match &common.input {
        Some(path) => feed(
            &mut h,
            "input",
            normalise_newlines(&read_text(path)?).as_bytes(),
        ),
        None => feed(&mut h, "input", b"reference"),
    }
    match &common.standards {
        Some(path) => feed(
            &mut h,
            "standards",
            normalise_newlines(&read_text(path)?).as_bytes(),
        ),
        None => feed(
            &mut h,
            "standards",
            normalise_newlines(default_standards).as_bytes(),
        ),
    }
    let digest = h.finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("sha256:{hex}"))
}

/// Text with CRLF line endings turned into LF. Used before hashing, so line endings do not change
/// a design basis.
pub fn normalise_newlines(text: &str) -> String {
    text.replace("\r\n", "\n")
}

fn feed(h: &mut Sha256, label: &str, bytes: &[u8]) {
    h.update(label.as_bytes());
    h.update([0u8]);
    h.update((bytes.len() as u64).to_le_bytes());
    h.update(bytes);
}

/// A text report with its design basis as the last line.
pub fn text_with_basis(mut text: String, basis: &str) -> String {
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("Design basis: {basis}\n"));
    text
}

/// A JSON report with its design basis as a top-level `design_basis` key.
pub fn json_with_basis(mut value: serde_json::Value, basis: &str) -> serde_json::Value {
    if let serde_json::Value::Object(map) = &mut value {
        map.insert(
            "design_basis".into(),
            serde_json::Value::String(basis.to_string()),
        );
    }
    value
}

/// A PDF is a binary file, so it needs `--out FILE` rather than going to the terminal.
pub fn require_out_for_pdf(common: &Common) -> Result<(), String> {
    if common.format_or("text") == "pdf" && common.out.is_none() {
        return Err("pdf is a binary file; give --out FILE".into());
    }
    Ok(())
}

/// Write the rendered report to `--out` or to stdout.
pub fn write_output(bytes: &[u8], out: Option<&Path>) -> Result<(), String> {
    match out {
        Some(path) => {
            fs::write(path, bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))
        }
        None => std::io::stdout()
            .write_all(bytes)
            .map_err(|e| e.to_string()),
    }
}

/// `--explain`: print the standards values the run read, with their provenance, and the formulas
/// behind the derived numbers, to stderr.
/// Stderr, so that stdout stays a clean report in every format.
pub fn explain(
    common: &Common,
    set: &tpt_civil_standards::StandardsSet,
    formulas: &[tpt_civil_standards::Formula],
) {
    if common.explain {
        eprintln!("{}", set.explain());
        if !formulas.is_empty() {
            eprintln!("Formulas:");
            for f in formulas {
                eprintln!("  {}: {}", f.quantity, f.expression);
            }
        }
    }
}

/// Read an `--input` file as text.
pub fn read_text(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// Parse an `--input` file into the app's raw type. Errors name the file's problem.
pub fn parse_toml<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|e| input_error(&e))
}

/// The message for a bad `--input` file: the parser's message (it gives the line and column),
/// plus a "did you mean" hint when an unknown key is close to a key the file may use.
pub fn input_error(err: &toml::de::Error) -> String {
    let msg = err.to_string();
    match did_you_mean(&msg) {
        Some(hint) => format!("input file: {msg}\n  did you mean `{hint}`?"),
        None => format!("input file: {msg}"),
    }
}

/// For a serde "unknown field `x`, expected one of `a`, `b`" message, the listed key closest to `x`
/// when it is a near miss (at most 3 edits, or a third of the length of `x`).
pub fn did_you_mean(msg: &str) -> Option<String> {
    let unknown = msg.split("unknown field `").nth(1)?.split('`').next()?;
    let listed = msg.split("expected one of ").nth(1)?;
    let candidates = listed.split('`').skip(1).step_by(2);
    candidates
        .map(|c| (edit_distance(unknown, c), c))
        .filter(|(d, _)| *d <= 3 || *d * 3 <= unknown.chars().count())
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c.to_string())
}

/// Levenshtein distance between two strings, counted in characters.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != *cb);
            cur[j + 1] = (prev[j] + cost).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Parse a number for a named flag, with a message that names it.
pub fn parse_num(name: &str, s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .map_err(|_| format!("{name} must be a number; got '{s}'"))
}

/// Run an app's `run` and turn its error into the standard exit code (2) and message.
pub fn exit_code(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::from(2)
        }
    }
}

/// The usual `main` body: split the arguments, print help, or run the app.
///
/// `usage` is the app's own help text (its USAGE block). The common options are appended.
pub fn main_with(
    usage: &str,
    run: impl FnOnce(&Common, &[String]) -> Result<(), String>,
) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match split(&args) {
        Ok(Parsed::Help) => {
            println!("{usage}\n\n{COMMON_USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Parsed::Run(common)) => {
            let rest = common.rest.clone();
            exit_code(run(&common, &rest))
        }
        Err(msg) => exit_code(Err(msg)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn common_flags_are_taken_and_app_flags_are_kept_in_order() {
        let Parsed::Run(c) = split(&args(
            "--height 3 --format json --as-of 2026-12-23 --type gravity --out x.json",
        ))
        .unwrap() else {
            panic!("expected a run");
        };
        assert_eq!(c.format.as_deref(), Some("json"));
        assert_eq!(c.out, Some(PathBuf::from("x.json")));
        assert_eq!(c.as_of, Some(Date::parse("2026-12-23").unwrap()));
        assert_eq!(c.rest, args("--height 3 --type gravity"));
    }

    #[test]
    fn inline_values_work_for_common_and_app_flags() {
        let Parsed::Run(c) = split(&args("--format=csv --height=4")).unwrap() else {
            panic!("expected a run");
        };
        assert_eq!(c.format.as_deref(), Some("csv"));
        assert_eq!(c.rest, args("--height=4"));
    }

    #[test]
    fn help_anywhere_wins_and_bad_values_are_errors() {
        assert_eq!(split(&args("--format json --help")).unwrap(), Parsed::Help);
        assert!(split(&args("--as-of 2026-02-30")).is_err());
        assert!(split(&args("--as-of soon")).is_err());
        assert!(split(&args("--out")).is_err());
    }

    #[test]
    fn default_as_of_is_today_and_explicit_as_of_is_fixed() {
        let fixed = Common {
            as_of: Some(Date::parse("2025-01-02").unwrap()),
            ..Common::default()
        };
        assert_eq!(fixed.as_of(), Date::parse("2025-01-02").unwrap());
        assert_eq!(Common::default().format_or("text"), "text");
    }
}

#[cfg(test)]
mod explain_flag_tests {
    use super::*;

    #[test]
    fn explain_is_a_switch_and_takes_no_value() {
        let args: Vec<String> = ["--explain", "--height", "3"].map(String::from).to_vec();
        let Parsed::Run(c) = split(&args).unwrap() else {
            panic!("expected a run");
        };
        assert!(c.explain);
        assert_eq!(c.rest, vec!["--height".to_string(), "3".to_string()]);
    }
}

#[cfg(test)]
mod basis_tests {
    use super::*;

    fn common(args: &str) -> Common {
        Common {
            as_of: Some(Date::parse("2026-12-23").unwrap()),
            rest: args.split_whitespace().map(String::from).collect(),
            ..Common::default()
        }
    }

    #[test]
    fn basis_is_stable_and_changes_with_the_inputs() {
        let a = design_basis("road", &common("--x 1"), "profile").unwrap();
        assert_eq!(
            a,
            design_basis("road", &common("--x 1"), "profile").unwrap()
        );
        assert!(a.starts_with("sha256:") && a.len() == "sha256:".len() + 64);
        assert_ne!(
            a,
            design_basis("road", &common("--x 2"), "profile").unwrap()
        );
        assert_ne!(a, design_basis("road", &common("--x 1"), "other").unwrap());
        assert_ne!(
            a,
            design_basis("bridge", &common("--x 1"), "profile").unwrap()
        );
    }

    #[test]
    fn basis_ignores_line_endings() {
        let dir = std::env::temp_dir().join(format!("tpt-civil-basis-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let lf = dir.join("lf.toml");
        let crlf = dir.join("crlf.toml");
        std::fs::write(&lf, "height_m = 3.0\nlength_m = 30.0\n").unwrap();
        std::fs::write(&crlf, "height_m = 3.0\r\nlength_m = 30.0\r\n").unwrap();
        let with = |p: &PathBuf| Common {
            input: Some(p.clone()),
            ..common("")
        };
        let a = design_basis("road", &with(&lf), "profile").unwrap();
        let b = design_basis("road", &with(&crlf), "profile").unwrap();
        assert_eq!(a, b, "CRLF and LF copies must give the same basis");
        assert_eq!(
            design_basis("road", &common(""), "a\r\nb").unwrap(),
            design_basis("road", &common(""), "a\nb").unwrap()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn basis_is_stamped_on_text_and_json() {
        let text = text_with_basis("Report\n".into(), "sha256:abc");
        assert!(text.ends_with("Design basis: sha256:abc\n"));
        let v = json_with_basis(serde_json::json!({"a": 1}), "sha256:abc");
        assert_eq!(v["design_basis"], "sha256:abc");
    }
}

#[cfg(test)]
mod hint_tests {
    use super::*;

    #[test]
    fn suggests_the_close_key_for_a_typo() {
        let msg = "unknown field `hieght_m`, expected one of `wall_type`, `height_m`, `length_m`";
        assert_eq!(did_you_mean(msg).as_deref(), Some("height_m"));
    }

    #[test]
    fn no_hint_for_a_key_nothing_resembles() {
        let msg = "unknown field `colour`, expected one of `wall_type`, `height_m`";
        assert_eq!(did_you_mean(msg), None);
        assert_eq!(did_you_mean("missing field `height_m`"), None);
    }

    #[test]
    fn edit_distance_counts_characters() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("height", "height"), 0);
        assert_eq!(edit_distance("", "abc"), 3);
    }
}
