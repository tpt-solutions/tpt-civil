//! Minimal calendar date for `date_checked` comparisons. No time zones, no clock access here:
//! callers pass "today" in, which keeps the functions pure and testable.

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateError(pub String);

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid date: {}", self.0)
    }
}

impl std::error::Error for DateError {}

impl Date {
    /// Parse `YYYY-MM-DD`.
    pub fn parse(s: &str) -> Result<Self, DateError> {
        let err = || DateError(s.to_string());
        let mut parts = s.split('-');
        let (y, m, d) = (parts.next(), parts.next(), parts.next());
        if parts.next().is_some() {
            return Err(err());
        }
        let (y, m, d) = match (y, m, d) {
            (Some(y), Some(m), Some(d)) if y.len() == 4 && m.len() == 2 && d.len() == 2 => {
                (y, m, d)
            }
            _ => return Err(err()),
        };
        let date = Date {
            year: y.parse().map_err(|_| err())?,
            month: m.parse().map_err(|_| err())?,
            day: d.parse().map_err(|_| err())?,
        };
        if !(1..=12).contains(&date.month)
            || date.day == 0
            || date.day > days_in_month(date.year, date.month)
        {
            return Err(err());
        }
        Ok(date)
    }

    /// Today's date in UTC, from the system clock. Used only by the binary.
    pub fn today_utc() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        Self::from_days_since_epoch(secs.div_euclid(86_400))
    }

    /// Add whole months, clamping the day to the end of the target month.
    pub fn add_months(self, months: u32) -> Self {
        let total = self.year * 12 + (self.month as i32 - 1) + months as i32;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u32;
        let day = self.day.min(days_in_month(year, month));
        Date { year, month, day }
    }

    /// Add whole days (negative to subtract).
    pub fn add_days(self, days: i64) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + days)
    }

    /// Days since 1970-01-01 (Hinnant's days-from-civil algorithm).
    fn days_since_epoch(self) -> i64 {
        let y = i64::from(if self.month <= 2 {
            self.year - 1
        } else {
            self.year
        });
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Days since 1970-01-01 (Howard Hinnant's civil-from-days algorithm, inverted).
    fn from_days_since_epoch(z: i64) -> Self {
        let z = z + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (if m <= 2 { y + 1 } else { y }) as i32;
        Date {
            year,
            month: m,
            day: d,
        }
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(y) => 29,
        _ => 28,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_displays() {
        let d = Date::parse("2026-12-23").unwrap();
        assert_eq!(d.to_string(), "2026-12-23");
    }

    #[test]
    fn rejects_malformed_and_impossible_dates() {
        for bad in [
            "2026-13-01",
            "2026-02-30",
            "26-01-01",
            "2026/01/01",
            "2026-01-01-01",
            "",
            "2025-02-29",
        ] {
            assert!(Date::parse(bad).is_err(), "{bad} should be rejected");
        }
        assert!(Date::parse("2024-02-29").is_ok());
    }

    #[test]
    fn add_months_clamps_day() {
        assert_eq!(
            Date::parse("2025-01-31").unwrap().add_months(1).to_string(),
            "2025-02-28"
        );
        assert_eq!(
            Date::parse("2025-11-15")
                .unwrap()
                .add_months(12)
                .to_string(),
            "2026-11-15"
        );
        assert_eq!(
            Date::parse("2025-12-01").unwrap().add_months(1).to_string(),
            "2026-01-01"
        );
    }

    #[test]
    fn epoch_conversion_is_correct() {
        assert_eq!(Date::from_days_since_epoch(0).to_string(), "1970-01-01");
        // 2000-03-01 is 11017 days after the epoch.
        assert_eq!(
            Date::from_days_since_epoch(11_017).to_string(),
            "2000-03-01"
        );
        // 2026-12-23 is 20,810 days after the epoch (20,454 to 2026-01-01, plus 356).
        assert_eq!(
            Date::from_days_since_epoch(20_810).to_string(),
            "2026-12-23"
        );
    }

    #[test]
    fn add_days_crosses_months_years_and_leap_days() {
        let d = |s: &str| Date::parse(s).unwrap();
        assert_eq!(d("2026-12-23").add_days(60), d("2027-02-21"));
        assert_eq!(d("2028-02-28").add_days(1), d("2028-02-29"));
        assert_eq!(d("2027-03-01").add_days(-1), d("2027-02-28"));
        assert_eq!(d("2026-12-23").add_days(0), d("2026-12-23"));
        assert_eq!(d("1970-01-01").add_days(0).to_string(), "1970-01-01");
    }
}
