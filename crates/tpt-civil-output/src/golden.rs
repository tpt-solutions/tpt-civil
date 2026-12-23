//! Golden-output harness (spec 9).
//!
//! A golden file is a committed reference JSON. Tests compare against it. Files are written
//! only when the environment variable `TPT_UPDATE_GOLDEN=1` is set, so a regeneration is an
//! explicit command and its diff can be reviewed:
//!
//! ```text
//! TPT_UPDATE_GOLDEN=1 cargo test --workspace
//! git diff -- '*.json'
//! ```

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub const UPDATE_ENV: &str = "TPT_UPDATE_GOLDEN";

#[derive(Debug)]
pub enum GoldenError {
    Missing {
        path: PathBuf,
    },
    Unreadable {
        path: PathBuf,
        reason: String,
    },
    Mismatch {
        path: PathBuf,
        at: String,
        expected: String,
        actual: String,
    },
}

impl fmt::Display for GoldenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GoldenError::Missing { path } => write!(
                f,
                "golden file {} is missing; create it with {UPDATE_ENV}=1 and review it",
                path.display()
            ),
            GoldenError::Unreadable { path, reason } => {
                write!(f, "golden file {} cannot be read: {reason}", path.display())
            }
            GoldenError::Mismatch {
                path,
                at,
                expected,
                actual,
            } => write!(
                f,
                "output differs from golden {} at {at}: expected {expected}, got {actual}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for GoldenError {}

/// Compare `actual` with the golden file at `path`. When `TPT_UPDATE_GOLDEN=1`, write the
/// golden file instead of comparing.
pub fn check_golden(path: &Path, actual: &Value) -> Result<(), GoldenError> {
    if std::env::var(UPDATE_ENV).as_deref() == Ok("1") {
        let mut text =
            serde_json::to_string_pretty(actual).map_err(|e| GoldenError::Unreadable {
                path: path.to_path_buf(),
                reason: format!("cannot write the JSON: {e}"),
            })?;
        text.push('\n');
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| GoldenError::Unreadable {
                path: path.to_path_buf(),
                reason: e.to_string(),
            })?;
        }
        fs::write(path, text).map_err(|e| GoldenError::Unreadable {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
        return Ok(());
    }
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(GoldenError::Missing {
                path: path.to_path_buf(),
            })
        }
        Err(e) => {
            return Err(GoldenError::Unreadable {
                path: path.to_path_buf(),
                reason: e.to_string(),
            })
        }
    };
    let expected: Value = serde_json::from_str(&text).map_err(|e| GoldenError::Unreadable {
        path: path.to_path_buf(),
        reason: e.to_string(),
    })?;
    match first_difference(&expected, actual, String::new()) {
        None => Ok(()),
        Some((at, e, a)) => Err(GoldenError::Mismatch {
            path: path.to_path_buf(),
            at: if at.is_empty() { "(root)".into() } else { at },
            expected: e,
            actual: a,
        }),
    }
}

/// Panic with a readable message if the output differs from the golden file.
pub fn assert_golden(path: &Path, actual: &Value) {
    if let Err(e) = check_golden(path, actual) {
        panic!("{e}");
    }
}

fn first_difference(
    expected: &Value,
    actual: &Value,
    at: String,
) -> Option<(String, String, String)> {
    match (expected, actual) {
        (Value::Object(e), Value::Object(a)) => {
            let mut keys: Vec<&String> = e.keys().chain(a.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                let path = format!("{at}.{k}");
                match (e.get(k), a.get(k)) {
                    (Some(ev), Some(av)) => {
                        if let Some(d) = first_difference(ev, av, path) {
                            return Some(d);
                        }
                    }
                    (ev, av) => {
                        return Some((path, short(ev), short(av)));
                    }
                }
            }
            None
        }
        (Value::Array(e), Value::Array(a)) => {
            if e.len() != a.len() {
                return Some((
                    format!("{at}.length"),
                    e.len().to_string(),
                    a.len().to_string(),
                ));
            }
            for (i, (ev, av)) in e.iter().zip(a).enumerate() {
                if let Some(d) = first_difference(ev, av, format!("{at}[{i}]")) {
                    return Some(d);
                }
            }
            None
        }
        (e, a) if e == a => None,
        (e, a) => Some((at, e.to_string(), a.to_string())),
    }
}

fn short(v: Option<&Value>) -> String {
    match v {
        Some(v) => v.to_string(),
        None => "(absent)".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("tpt-civil-golden-tests");
        fs::create_dir_all(&dir).unwrap();
        dir.join(name)
    }

    #[test]
    fn detects_a_changed_value_and_names_its_path() {
        let path = temp_path("changed.json");
        fs::write(&path, r#"{"derived":{"concrete_m3":10.5,"rebar_t":[1,2]}}"#).unwrap();
        let err = check_golden(
            &path,
            &json!({"derived":{"concrete_m3":10.6,"rebar_t":[1,2]}}),
        )
        .unwrap_err();
        match err {
            GoldenError::Mismatch { at, .. } => assert_eq!(at, ".derived.concrete_m3"),
            other => panic!("unexpected {other}"),
        }
    }

    #[test]
    fn matches_identical_output_and_flags_missing_keys() {
        let path = temp_path("same.json");
        fs::write(&path, r#"{"a":1,"b":[true]}"#).unwrap();
        assert!(check_golden(&path, &json!({"a":1,"b":[true]})).is_ok());
        assert!(check_golden(&path, &json!({"a":1})).is_err());
    }

    #[test]
    fn missing_file_says_how_to_create_it() {
        let path = temp_path("does-not-exist.json");
        let _ = fs::remove_file(&path);
        let msg = check_golden(&path, &json!({})).unwrap_err().to_string();
        assert!(msg.contains(UPDATE_ENV));
    }
}
