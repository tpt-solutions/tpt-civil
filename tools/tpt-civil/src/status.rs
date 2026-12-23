//! `civil profile status FILE`: every value in a region profile, with its review state, review
//! date, owner and source. It always exits 0. Use `civil profile check` to fail a build.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use tpt_civil_cli::read_text;
use tpt_civil_standards::{Date, Provenanced, StandardsSet};

/// Where a value stands. Checked in this order: a placeholder is reported as one, whatever its
/// review date says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Placeholder,
    NotReviewed,
    /// Reviewed, and its 12-month limit falls within the `--due-within` days.
    DueSoon,
    Expired,
    Reviewed,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Placeholder => "placeholder",
            State::NotReviewed => "not reviewed",
            State::DueSoon => "due soon",
            State::Expired => "over 12 months",
            State::Reviewed => "reviewed",
        }
    }
}

/// One line of the status table.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub key: String,
    pub state: State,
    pub date_checked: String,
    pub owner: String,
    pub source: String,
}

/// Status of each value in `values`, in key order.
pub fn rows(values: &[(&String, &Provenanced)], as_of: Date, due_within: i64) -> Vec<Row> {
    values
        .iter()
        .map(|(key, p)| Row {
            key: (*key).clone(),
            state: state_of(p, as_of, due_within),
            date_checked: p.date_checked.clone(),
            owner: p.owner.clone(),
            source: p.source.clone(),
        })
        .collect()
}

fn state_of(p: &Provenanced, as_of: Date, due_within: i64) -> State {
    if p.source == "project assumption"
        || p.source.contains("placeholder")
        || p.clause.to_lowercase().contains("placeholder")
    {
        State::Placeholder
    } else if p.date_checked.is_empty() {
        State::NotReviewed
    } else {
        match Date::parse(&p.date_checked) {
            Ok(checked) => {
                let limit = checked.add_months(12);
                if limit < as_of {
                    State::Expired
                } else if limit <= as_of.add_days(due_within) {
                    State::DueSoon
                } else {
                    State::Reviewed
                }
            }
            Err(_) => State::Reviewed,
        }
    }
}

/// `civil profile status FILE [--app NAME] [--as-of DATE] [--due-within DAYS]`
pub fn run(args: &[String]) -> Result<ExitCode, String> {
    let f = crate::flags(args, &["--app", "--as-of", "--due-within"], &[])?;
    let [file] = f.positional.as_slice() else {
        return Err("profile status needs one FILE".into());
    };
    let as_of = match f.value("--as-of") {
        Some(s) => Date::parse(s).map_err(|e| e.to_string())?,
        None => Date::today_utc(),
    };
    let due_within: Option<i64> = match f.value("--due-within") {
        Some(d) => Some(
            d.parse::<i64>()
                .ok()
                .filter(|n| *n >= 0)
                .ok_or("--due-within must be a whole number of days, 0 or more")?,
        ),
        None => None,
    };
    let profile = load(Path::new(file))?;
    let keys: Option<BTreeSet<String>> = match f.value("--app") {
        Some(app) => Some(crate::app_keys(app)?),
        None => None,
    };
    let values: Vec<(&String, &Provenanced)> = profile
        .values
        .iter()
        .filter(|(k, _)| keys.as_ref().is_none_or(|ks| ks.contains(k.as_str())))
        .collect();
    let table = rows(&values, as_of, due_within.unwrap_or(0));
    print!("{}", to_text(file, &table, as_of));
    // With --due-within, a value that is over its limit or due within the days fails the run.
    let attention = table
        .iter()
        .any(|r| matches!(r.state, State::Expired | State::DueSoon));
    Ok(if due_within.is_some() && attention {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    })
}

fn load(path: &Path) -> Result<StandardsSet, String> {
    StandardsSet::from_toml_str(&read_text(path)?).map_err(|e| e.to_string())
}

/// The table as text, with a count for each state and the values with no owner.
pub fn to_text(file: &str, rows: &[Row], as_of: Date) -> String {
    let mut s = format!("PROFILE STATUS: {file} (measured at {as_of})\n\n");
    let width = rows.iter().map(|r| r.key.len()).max().unwrap_or(3).max(3);
    for r in rows {
        let date = if r.date_checked.is_empty() {
            "-".to_string()
        } else {
            r.date_checked.clone()
        };
        let owner = if r.owner.trim().is_empty() {
            "(no owner)".to_string()
        } else {
            r.owner.clone()
        };
        s.push_str(&format!(
            "  {:<14} {:<width$}  {:<10}  {:<12}  {}\n",
            r.state.label(),
            r.key,
            date,
            owner,
            r.source,
            width = width
        ));
    }
    let count = |st: State| rows.iter().filter(|r| r.state == st).count();
    let no_owner = rows.iter().filter(|r| r.owner.trim().is_empty()).count();
    s.push_str(&format!(
        "\n{} value(s): {} reviewed, {} due soon, {} not reviewed, {} over 12 months, {} placeholder. {} with no owner.\n",
        rows.len(),
        count(State::Reviewed),
        count(State::DueSoon),
        count(State::NotReviewed),
        count(State::Expired),
        count(State::Placeholder),
        no_owner
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(source: &str, clause: &str, date: &str, owner: &str) -> Provenanced {
        Provenanced {
            value: 1.0,
            unit: "m".into(),
            source: source.into(),
            clause: clause.into(),
            date_checked: date.into(),
            owner: owner.into(),
        }
    }

    #[test]
    fn states_follow_the_review_date_and_placeholders() {
        let today = Date::parse("2026-12-23").unwrap();
        assert_eq!(
            state_of(&value("code", "c", "", ""), today, 0),
            State::NotReviewed
        );
        assert_eq!(
            state_of(&value("code", "c", "2026-01-01", ""), today, 0),
            State::Reviewed
        );
        assert_eq!(
            state_of(&value("code", "c", "2025-06-01", ""), today, 0),
            State::Expired
        );
        assert_eq!(
            state_of(
                &value("project assumption", "c", "2026-01-01", ""),
                today,
                0
            ),
            State::Placeholder
        );
        assert_eq!(
            state_of(&value("code", "placeholder class", "", ""), today, 0),
            State::Placeholder
        );
    }

    #[test]
    fn due_soon_is_inside_the_window_before_the_12_month_limit() {
        let today = Date::parse("2026-12-23").unwrap();
        // Reviewed 2025-12-30: the limit is 2026-12-30, seven days after today.
        let near = value("code", "c", "2025-12-30", "");
        assert_eq!(state_of(&near, today, 60), State::DueSoon);
        assert_eq!(state_of(&near, today, 3), State::Reviewed);
        // Reviewed 2025-12-01: the limit has passed.
        assert_eq!(
            state_of(&value("code", "c", "2025-12-01", ""), today, 60),
            State::Expired
        );
    }

    #[test]
    fn text_counts_states_and_missing_owners() {
        let today = Date::parse("2026-12-23").unwrap();
        let a = value("code", "c", "2026-01-01", "Ana");
        let b = value("code", "c", "", "");
        let (ka, kb) = ("a_key".to_string(), "b_key".to_string());
        let table = rows(&[(&ka, &a), (&kb, &b)], today, 0);
        let text = to_text("p.toml", &table, today);
        assert!(text.contains("reviewed"));
        assert!(text.contains("(no owner)"));
        assert!(text.contains("2 value(s): 1 reviewed, 0 due soon, 1 not reviewed, 0 over 12 months, 0 placeholder. 1 with no owner."));
    }
}
