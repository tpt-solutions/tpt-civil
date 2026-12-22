//! Indicative bill of quantities (spec 5.5, 6).
//!
//! Rounding follows the JavaScript prototype so the Rust port can be compared with it:
//! quantities and costs are rounded to 2 dp, the cost of a line uses the unrounded quantity,
//! the total is the sum of rounded line costs (then rounded), and cost per unit of the main
//! quantity is the rounded total divided by the unrounded main quantity.

use std::fmt;

use thiserror::Error;

/// Source of unit rates, keyed by name. Implemented by each domain's standards.
pub trait RateCatalogue {
    /// Rate per unit in the catalogue's currency, or `None` when the key is unknown.
    fn unit_rate(&self, key: &str) -> Option<f64>;

    /// Currency and tax basis printed on the BOQ, e.g. "USD excl. sales tax". Comes from the
    /// region profile, so nothing about a particular country is built into this crate.
    fn currency_label(&self) -> String {
        "currency not set".into()
    }
}

/// One BOQ line to be priced.
#[derive(Debug, Clone, PartialEq)]
pub struct BoqInput {
    pub item: String,
    /// Unrounded quantity.
    pub quantity: f64,
    pub unit: &'static str,
    /// Key into the `RateCatalogue`.
    pub rate_key: &'static str,
}

/// A priced BOQ line.
#[derive(Debug, Clone, PartialEq)]
pub struct BoqLine {
    pub item: String,
    /// Rounded to 2 dp.
    pub quantity: f64,
    pub unit: &'static str,
    pub rate: f64,
    /// Rounded to 2 dp, computed from the unrounded quantity.
    pub cost: f64,
}

/// A priced BOQ.
#[derive(Debug, Clone, PartialEq)]
pub struct Boq {
    pub lines: Vec<BoqLine>,
    /// Currency and tax basis of every rate and total in this BOQ.
    pub currency_label: String,
    /// Sum of the rounded line costs, rounded to 2 dp.
    pub total: f64,
    /// Total per unit of the main quantity (e.g. per m² of wall face), rounded to 2 dp.
    pub cost_per_main_unit: f64,
    pub main_unit: &'static str,
}

#[derive(Debug, Error, Clone, PartialEq)]
pub enum BoqError {
    #[error("no unit rate for '{0}' in the rate catalogue")]
    MissingRate(String),

    #[error("main quantity must be greater than zero to compute cost per unit; got {0}")]
    NonPositiveMainQuantity(f64),
}

/// Round to 2 dp, ties towards +infinity as `Math.round` does (identical for positive values).
pub fn round2(n: f64) -> f64 {
    (n * 100.0).round() / 100.0
}

/// Price the lines. `main_quantity` is the quantity that `cost_per_main_unit` divides by.
pub fn build_boq(
    inputs: &[BoqInput],
    catalogue: &dyn RateCatalogue,
    main_quantity: f64,
    main_unit: &'static str,
) -> Result<Boq, BoqError> {
    if main_quantity.is_nan() || main_quantity <= 0.0 {
        return Err(BoqError::NonPositiveMainQuantity(main_quantity));
    }
    let mut lines = Vec::with_capacity(inputs.len());
    for input in inputs {
        let rate = catalogue
            .unit_rate(input.rate_key)
            .ok_or_else(|| BoqError::MissingRate(input.rate_key.to_string()))?;
        lines.push(BoqLine {
            item: input.item.clone(),
            quantity: round2(input.quantity),
            unit: input.unit,
            rate,
            cost: round2(input.quantity * rate),
        });
    }
    let total = round2(lines.iter().fold(0.0, |t, l| t + l.cost));
    Ok(Boq {
        lines,
        total,
        cost_per_main_unit: round2(total / main_quantity),
        main_unit,
        currency_label: catalogue.currency_label(),
    })
}

impl fmt::Display for Boq {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for l in &self.lines {
            writeln!(
                f,
                "{:<28} {:>12.2} {:<3} {:>10.2} {:>14.2}",
                l.item, l.quantity, l.unit, l.rate, l.cost
            )?;
        }
        writeln!(
            f,
            "{:<28} {:>43.2}",
            format!("Total ({})", self.currency_label),
            self.total
        )?;
        write!(
            f,
            "Cost per {} {:>26.2}",
            self.main_unit, self.cost_per_main_unit
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct Table(BTreeMap<&'static str, f64>);

    impl RateCatalogue for Table {
        fn unit_rate(&self, key: &str) -> Option<f64> {
            self.0.get(key).copied()
        }
    }

    fn table() -> Table {
        Table(BTreeMap::from([("a", 40.0), ("b", 450.0)]))
    }

    #[test]
    fn rounding_matches_prototype_rules() {
        assert_eq!(round2(1.005_f64), 1.0); // binary representation, as in JS
        assert_eq!(round2(2.5), 2.5);
        assert_eq!(round2(0.126), 0.13);
    }

    #[test]
    fn total_equals_sum_of_lines() {
        let inputs = [
            BoqInput {
                item: "Excavation".into(),
                quantity: 12.345,
                unit: "m3",
                rate_key: "a",
            },
            BoqInput {
                item: "Concrete".into(),
                quantity: 7.891,
                unit: "m3",
                rate_key: "b",
            },
        ];
        let boq = build_boq(&inputs, &table(), 30.0, "m2").unwrap();
        let sum: f64 = boq.lines.iter().map(|l| l.cost).sum();
        assert!((boq.total - round2(sum)).abs() < 1e-9);
        assert_eq!(boq.lines[0].quantity, 12.35);
        // Cost uses the unrounded quantity: 12.345 * 40 = 493.8, rounded 493.8.
        assert_eq!(boq.lines[0].cost, round2(12.345 * 40.0));
    }

    #[test]
    fn cost_per_main_unit_divides_by_unrounded_main_quantity() {
        let inputs = [BoqInput {
            item: "x".into(),
            quantity: 10.0,
            unit: "m3",
            rate_key: "a",
        }];
        let boq = build_boq(&inputs, &table(), 3.0, "m2").unwrap();
        assert_eq!(boq.total, 400.0);
        assert_eq!(boq.cost_per_main_unit, round2(400.0 / 3.0));
    }

    #[test]
    fn missing_rate_and_bad_main_quantity_are_errors() {
        let inputs = [BoqInput {
            item: "x".into(),
            quantity: 1.0,
            unit: "m",
            rate_key: "zz",
        }];
        assert_eq!(
            build_boq(&inputs, &table(), 1.0, "m2"),
            Err(BoqError::MissingRate("zz".into()))
        );
        assert!(matches!(
            build_boq(&[], &table(), 0.0, "m2"),
            Err(BoqError::NonPositiveMainQuantity(_))
        ));
    }
}
