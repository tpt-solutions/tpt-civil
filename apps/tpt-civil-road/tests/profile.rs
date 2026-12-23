//! A region profile changes the currency label of every BOQ it prices, and nothing else.

use tpt_civil_road::{build_report, RoadInputs, REFERENCE_NZ_TOML};
use tpt_civil_standards::{Date, StandardsSet};

fn profile(currency: &str, tax: &str) -> StandardsSet {
    let text = REFERENCE_NZ_TOML
        .replace("currency = \"NZD\"", &format!("currency = \"{currency}\""))
        .replace("tax_label = \"ex GST\"", &format!("tax_label = \"{tax}\""));
    StandardsSet::from_toml_str(&text).unwrap()
}

#[test]
fn currency_label_follows_the_profile() {
    let today = Date::parse("2026-12-23").unwrap();
    let road = RoadInputs::reference_rural_2km().unwrap();
    let nz = build_report(&road, &profile("NZD", "ex GST"), today).unwrap();
    let us = build_report(&road, &profile("USD", "excl. sales tax"), today).unwrap();
    assert_eq!(nz.boq.currency_label, "NZD ex GST");
    assert_eq!(us.boq.currency_label, "USD excl. sales tax");
    // Same quantities and rates: only the label differs, so the totals match.
    assert_eq!(nz.boq.total, us.boq.total);
    assert!(us.boq.to_string().contains("Total (USD excl. sales tax)"));
}
