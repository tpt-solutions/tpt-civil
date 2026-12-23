//! `civil diff A.json B.json`: what changed between two saved runs (any app's `--format json`).
//!
//! Compares the two documents path by path. Prints each changed value, each added path and each
//! removed path. Numbers are compared exactly, which is what a golden-output review needs.

use serde_json::Value;

/// One difference between two documents.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Changed {
        path: String,
        from: String,
        to: String,
    },
    Added {
        path: String,
        value: String,
    },
    Removed {
        path: String,
        value: String,
    },
}

impl std::fmt::Display for Change {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Change::Changed { path, from, to } => write!(f, "changed {path}: {from} -> {to}"),
            Change::Added { path, value } => write!(f, "added   {path}: {value}"),
            Change::Removed { path, value } => write!(f, "removed {path}: {value}"),
        }
    }
}

/// All differences between `a` and `b`, in document order.
pub fn diff(a: &Value, b: &Value) -> Vec<Change> {
    let mut out = Vec::new();
    walk("$", a, b, &mut out);
    out
}

fn walk(path: &str, a: &Value, b: &Value, out: &mut Vec<Change>) {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            for (key, xv) in x {
                let p = format!("{path}.{key}");
                match y.get(key) {
                    Some(yv) => walk(&p, xv, yv, out),
                    None => out.push(Change::Removed {
                        path: p,
                        value: short(xv),
                    }),
                }
            }
            for (key, yv) in y {
                if !x.contains_key(key) {
                    out.push(Change::Added {
                        path: format!("{path}.{key}"),
                        value: short(yv),
                    });
                }
            }
        }
        (Value::Array(x), Value::Array(y)) => {
            for i in 0..x.len().max(y.len()) {
                let p = format!("{path}[{i}]");
                match (x.get(i), y.get(i)) {
                    (Some(xv), Some(yv)) => walk(&p, xv, yv, out),
                    (Some(xv), None) => out.push(Change::Removed {
                        path: p,
                        value: short(xv),
                    }),
                    (None, Some(yv)) => out.push(Change::Added {
                        path: p,
                        value: short(yv),
                    }),
                    (None, None) => {}
                }
            }
        }
        _ if a == b => {}
        _ => out.push(Change::Changed {
            path: path.to_string(),
            from: short(a),
            to: short(b),
        }),
    }
}

/// A short rendering of a value for the change list. Long strings are cut.
fn short(v: &Value) -> String {
    let s = v.to_string();
    if s.chars().count() > 80 {
        let cut: String = s.chars().take(77).collect();
        format!("{cut}...")
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn identical_documents_have_no_changes() {
        let a = json!({"boq": [{"cost": 1.0}], "total": 1.0});
        assert!(diff(&a, &a.clone()).is_empty());
    }

    #[test]
    fn a_changed_number_is_reported_with_its_path() {
        let a = json!({"boq": [{"cost": 1.0}, {"cost": 2.0}]});
        let b = json!({"boq": [{"cost": 1.0}, {"cost": 2.5}]});
        assert_eq!(
            diff(&a, &b),
            vec![Change::Changed {
                path: "$.boq[1].cost".into(),
                from: "2.0".into(),
                to: "2.5".into(),
            }]
        );
    }

    #[test]
    fn added_and_removed_keys_and_items_are_reported() {
        let a = json!({"x": 1, "list": [1, 2]});
        let b = json!({"y": 2, "list": [1]});
        let changes = diff(&a, &b);
        assert!(changes
            .iter()
            .any(|c| matches!(c, Change::Removed { path, .. } if path == "$.x")));
        assert!(changes
            .iter()
            .any(|c| matches!(c, Change::Added { path, .. } if path == "$.y")));
        assert!(changes
            .iter()
            .any(|c| matches!(c, Change::Removed { path, .. } if path == "$.list[1]")));
    }
}
