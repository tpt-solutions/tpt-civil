//! Standards values with provenance (spec 5.6, 7).
//!
//! A `StandardsSet` is loaded from a TOML file so that values and their sources can be
//! reviewed without changing code. Every numeric value records its unit, source
//! (for example a national design code clause, or "project assumption"), clause and the date it was
//! checked. An empty `date_checked` means "not yet reviewed".

mod date;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use date::{Date, DateError};

/// One derived number and the steps that produced it, listed by `--explain`. The expression
/// carries the input values substituted in, so the arithmetic can be checked by hand.
#[derive(Debug, Clone, PartialEq)]
pub struct Formula {
    /// What is being computed, with its unit, e.g. "earth thrust (kN/m)".
    pub quantity: String,
    /// The steps and the result, e.g. "0.5 x 0.33 x 18.00 x 3.00^2 = 27.00".
    pub expression: String,
}

impl Formula {
    pub fn new(quantity: &str, expression: String) -> Self {
        Formula {
            quantity: quantity.to_string(),
            expression,
        }
    }
}

/// One numeric standards value and where it comes from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provenanced {
    pub value: f64,
    pub unit: String,
    pub source: String,
    #[serde(default)]
    pub clause: String,
    /// ISO date (YYYY-MM-DD). Empty until reviewed.
    #[serde(default)]
    pub date_checked: String,
    /// Who is responsible for this value (a name or a role). Empty until assigned. Shown by
    /// `civil profile status` and `civil init-region`.
    #[serde(default)]
    pub owner: String,
}

/// A named set of standards values, plus text metadata.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StandardsSet {
    #[serde(default)]
    pub meta: BTreeMap<String, String>,
    #[serde(default)]
    pub values: BTreeMap<String, Provenanced>,
    /// Keys read through `provenanced` (and so `value`) since the set was loaded, for `explain`.
    #[serde(skip)]
    reads: RefCell<BTreeSet<String>>,
}

#[derive(Debug, Error)]
pub enum StandardsError {
    #[error("standards file does not parse: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("standards value '{key}' is missing")]
    Missing { key: String },

    #[error("standards value '{key}' must be finite; got {value}")]
    NotFinite { key: String, value: f64 },

    #[error("profile [meta] must set '{0}' (see docs/regions.md)")]
    MissingMeta(&'static str),

    #[error("cannot read standards file {path}: {message}")]
    Io { path: String, message: String },

    #[error("standards value '{key}' has an invalid date_checked '{date}' (expected YYYY-MM-DD)")]
    BadDate { key: String, date: String },
}

/// Read and parse a region profile from a file on disk.
pub fn read_standards_file(path: &std::path::Path) -> Result<StandardsSet, StandardsError> {
    let text = std::fs::read_to_string(path).map_err(|e| StandardsError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    StandardsSet::from_toml_str(&text)
}

impl StandardsSet {
    /// Parse a standards file and check that every value is finite.
    pub fn from_toml_str(text: &str) -> Result<Self, StandardsError> {
        let set: StandardsSet = toml::from_str(text)?;
        for required in ["region", "currency"] {
            if set.meta_text(required).is_none_or(|v| v.trim().is_empty()) {
                return Err(StandardsError::MissingMeta(required));
            }
        }
        for (key, p) in &set.values {
            if !p.value.is_finite() {
                return Err(StandardsError::NotFinite {
                    key: key.clone(),
                    value: p.value,
                });
            }
            if !p.date_checked.is_empty() && Date::parse(&p.date_checked).is_err() {
                return Err(StandardsError::BadDate {
                    key: key.clone(),
                    date: p.date_checked.clone(),
                });
            }
        }
        Ok(set)
    }

    /// Numeric value by key.
    pub fn value(&self, key: &str) -> Result<f64, StandardsError> {
        self.provenanced(key).map(|p| p.value)
    }

    /// Value with provenance by key.
    pub fn provenanced(&self, key: &str) -> Result<&Provenanced, StandardsError> {
        let p = self
            .values
            .get(key)
            .ok_or_else(|| StandardsError::Missing {
                key: key.to_string(),
            })?;
        self.reads.borrow_mut().insert(key.to_string());
        Ok(p)
    }

    /// What the run used: each value read so far, with its unit and provenance. Written to
    /// stderr by `--explain`. Values the model never reads are left out.
    pub fn explain(&self) -> String {
        let reads = self.reads.borrow();
        let mut s = format!(
            "Standards values used (region {}, {}):\n",
            self.region(),
            self.currency_label()
        );
        if reads.is_empty() {
            s.push_str("  none\n");
        }
        for key in reads.iter() {
            if let Some(p) = self.values.get(key) {
                let checked = if p.date_checked.is_empty() {
                    "not reviewed".to_string()
                } else {
                    format!("checked {}", p.date_checked)
                };
                let clause = if p.clause.is_empty() {
                    String::new()
                } else {
                    format!("; {}", p.clause)
                };
                let unit = if p.unit.is_empty() || p.unit == "-" {
                    String::new()
                } else {
                    format!(" {}", p.unit)
                };
                s.push_str(&format!(
                    "  {key} = {}{unit}  [{}{clause}; {checked}]\n",
                    p.value, p.source
                ));
            }
        }
        s
    }

    /// Currency and tax basis for printing, from the profile's `currency` and `tax_label`
    /// metadata, e.g. "NZD ex GST" or "EUR incl. VAT". Missing parts are left out.
    pub fn currency_label(&self) -> String {
        let parts: Vec<&str> = [self.meta_text("currency"), self.meta_text("tax_label")]
            .into_iter()
            .flatten()
            .filter(|s| !s.trim().is_empty())
            .collect();
        if parts.is_empty() {
            "currency not set".into()
        } else {
            parts.join(" ")
        }
    }

    /// Region code from the profile metadata (e.g. "NZ", "AU", "GB"), or "unspecified".
    pub fn region(&self) -> &str {
        self.meta_text("region").unwrap_or("unspecified")
    }

    /// Text metadata by key, if present.
    pub fn meta_text(&self, key: &str) -> Option<&str> {
        self.meta.get(key).map(String::as_str)
    }
}

/// Warnings for rates whose `date_checked` is empty or more than 12 months before `today`.
/// Only keys starting with `prefix` are checked (e.g. `"rate_"`). Pure: `today` is passed in.
pub fn stale_warnings(set: &StandardsSet, prefix: &str, today: Date) -> Vec<String> {
    set.values
        .iter()
        .filter(|(key, _)| key.starts_with(prefix))
        .filter_map(|(key, p)| {
            if p.date_checked.is_empty() {
                return Some(format!("{key}: not yet reviewed (date_checked is empty)"));
            }
            // Parsed in from_toml_str; fall back to a warning rather than panicking.
            match Date::parse(&p.date_checked) {
                Ok(checked) if checked.add_months(12) < today => Some(format!(
                    "{key}: last checked {}, more than 12 months ago",
                    p.date_checked
                )),
                Ok(_) => None,
                Err(_) => Some(format!(
                    "{key}: date_checked '{}' is not a valid date",
                    p.date_checked
                )),
            }
        })
        .collect()
}

/// One warning saying how many non-rate (engineering) values have a review date, when some do
/// not. `None` when the profile has no such values or every one has `date_checked` set.
/// Rates are left to [`stale_warnings`].
pub fn engineering_review_warning(set: &StandardsSet) -> Option<String> {
    let mut total = 0usize;
    let mut reviewed = 0usize;
    for (key, p) in &set.values {
        if key.starts_with("rate_") {
            continue;
        }
        total += 1;
        if !p.date_checked.is_empty() {
            reviewed += 1;
        }
    }
    if total == 0 || reviewed == total {
        return None;
    }
    Some(format!(
        "engineering values: {reviewed} of {total} reviewed; the rest are project assumptions, \
         not checked against a source (see docs/engineering-placeholders.md)"
    ))
}

/// Everything a report says about the profile's review state: the engineering summary, then the
/// rate warnings from [`stale_warnings`].
pub fn review_warnings(set: &StandardsSet, today: Date) -> Vec<String> {
    let mut out: Vec<String> = engineering_review_warning(set).into_iter().collect();
    out.extend(stale_warnings(set, "rate_", today));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engineering_summary_counts_unreviewed_values() {
        let text = r#"
[meta]
name = "test"
region = "XX"
currency = "USD"
tax_label = "excl. sales tax"

[values.rate_a]
value = 1.0
unit = "currency/m"
source = "quote"
clause = "q"
date_checked = "2026-01-01"

[values.k_a]
value = 2.0
unit = "-"
source = "project assumption"
clause = "placeholder"
date_checked = ""

[values.k_b]
value = 3.0
unit = "-"
source = "Ref 1 clause 2"
clause = "2"
date_checked = "2026-01-01"
"#;
        let set = StandardsSet::from_toml_str(text).unwrap();
        assert_eq!(
            engineering_review_warning(&set).unwrap(),
            "engineering values: 1 of 2 reviewed; the rest are project assumptions, not checked \
             against a source (see docs/engineering-placeholders.md)"
        );
    }

    #[test]
    fn no_summary_when_every_engineering_value_is_reviewed() {
        let text = r#"
[meta]
name = "test"
region = "XX"
currency = "USD"
tax_label = "excl. sales tax"

[values.k_b]
value = 3.0
unit = "-"
source = "Ref 1 clause 2"
clause = "2"
date_checked = "2026-01-01"
"#;
        let set = StandardsSet::from_toml_str(text).unwrap();
        assert!(engineering_review_warning(&set).is_none());
    }

    const SAMPLE: &str = r#"
[meta]
name = "test"
region = "XX"
currency = "USD"
tax_label = "excl. sales tax"

[values.rate_a]
value = 10.0
unit = "NZD/m3"
source = "project assumption"
clause = ""
date_checked = "2025-06-01"

[values.rate_b]
value = 5.0
unit = "NZD/m"
source = "project assumption"

[values.ka]
value = 0.333
unit = "-"
source = "project assumption"
date_checked = ""
"#;

    #[test]
    fn parses_values_and_meta() {
        let set = StandardsSet::from_toml_str(SAMPLE).unwrap();
        assert_eq!(set.meta_text("name"), Some("test"));
        assert_eq!(set.value("rate_a").unwrap(), 10.0);
        assert_eq!(set.provenanced("rate_b").unwrap().clause, "");
    }

    #[test]
    fn missing_key_is_a_typed_error() {
        let set = StandardsSet::from_toml_str(SAMPLE).unwrap();
        assert!(matches!(
            set.value("nope"),
            Err(StandardsError::Missing { .. })
        ));
    }

    #[test]
    fn currency_label_and_region_come_from_meta() {
        let set = StandardsSet::from_toml_str(SAMPLE).unwrap();
        assert_eq!(set.currency_label(), "USD excl. sales tax");
        assert_eq!(set.region(), "XX");
        let no_tax = SAMPLE.replace("tax_label = \"excl. sales tax\"\n", "");
        assert_eq!(
            StandardsSet::from_toml_str(&no_tax)
                .unwrap()
                .currency_label(),
            "USD"
        );
    }

    #[test]
    fn profile_must_declare_region_and_currency() {
        let no_currency = SAMPLE.replace("currency = \"USD\"\n", "");
        assert!(matches!(
            StandardsSet::from_toml_str(&no_currency),
            Err(StandardsError::MissingMeta("currency"))
        ));
        let blank_region = SAMPLE.replace("region = \"XX\"", "region = \"  \"");
        assert!(matches!(
            StandardsSet::from_toml_str(&blank_region),
            Err(StandardsError::MissingMeta("region"))
        ));
    }

    #[test]
    fn rejects_bad_date_and_bad_toml() {
        let bad_date = SAMPLE.replace("2025-06-01", "01/06/2025");
        assert!(matches!(
            StandardsSet::from_toml_str(&bad_date),
            Err(StandardsError::BadDate { .. })
        ));
        assert!(matches!(
            StandardsSet::from_toml_str("[values.x"),
            Err(StandardsError::Parse(_))
        ));
    }

    #[test]
    fn stale_warnings_cover_empty_old_and_fresh() {
        let set = StandardsSet::from_toml_str(SAMPLE).unwrap();
        let today = Date::parse("2026-12-23").unwrap();
        let w = stale_warnings(&set, "rate_", today);
        // rate_a checked 2025-06-01 is more than 12 months before 2026-12-23.
        assert!(w
            .iter()
            .any(|s| s.starts_with("rate_a") && s.contains("more than 12 months")));
        // rate_b has no date_checked.
        assert!(w
            .iter()
            .any(|s| s.starts_with("rate_b") && s.contains("not yet reviewed")));
        // Non-rate keys are not checked.
        assert!(!w.iter().any(|s| s.starts_with("ka")));

        let fresh_today = Date::parse("2025-07-01").unwrap();
        let w2 = stale_warnings(&set, "rate_", fresh_today);
        assert!(!w2.iter().any(|s| s.starts_with("rate_a")));
    }
}

#[cfg(test)]
mod explain_tests {
    use super::*;

    const PROFILE: &str = r#"
[meta]
region = "NZ"
currency = "NZD"
tax_label = "ex GST"

[values.rate_used]
value = 450.0
unit = "NZD/m3"
source = "Supplier quote"
clause = "Q-17"
date_checked = "2026-01-10"

[values.rate_unused]
value = 9.0
unit = "NZD/m3"
source = "project assumption"
clause = "placeholder"
"#;

    #[test]
    fn explain_lists_only_the_values_that_were_read() {
        let set = StandardsSet::from_toml_str(PROFILE).unwrap();
        assert!(set.explain().contains("  none"));
        set.value("rate_used").unwrap();
        let text = set.explain();
        assert!(text.contains("rate_used = 450 NZD/m3"), "{text}");
        assert!(
            text.contains("Supplier quote; Q-17; checked 2026-01-10"),
            "{text}"
        );
        assert!(!text.contains("rate_unused"), "{text}");
    }

    #[test]
    fn a_value_never_reviewed_says_so() {
        let set = StandardsSet::from_toml_str(PROFILE).unwrap();
        set.value("rate_unused").unwrap();
        assert!(set.explain().contains("not reviewed"));
    }
}
