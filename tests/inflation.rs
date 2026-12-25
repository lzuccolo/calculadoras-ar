use chrono::NaiveDate;

use ar_calculators::inflation::{InflationError, InflationSeries, accumulate, parse_inflation};

const FIXTURE: &str = include_str!("fixtures/inflation.json");

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

fn series() -> InflationSeries {
    InflationSeries::from_points(vec![
        (day("2024-01-31"), 10.0),
        (day("2024-02-29"), 10.0),
        (day("2024-03-31"), 5.0),
    ])
    .unwrap()
}

#[test]
fn the_real_bcra_response_is_parsed_by_month() {
    let series = parse_inflation(FIXTURE).unwrap();
    assert_eq!(series.len(), 83);
    assert_eq!(series.first(), (day("2020-01-01"), 2.3));
    assert_eq!(series.last(), (day("2026-11-01"), 1.5));
}

#[test]
fn monthly_variations_after_the_start_month_are_compounded() {
    let result = accumulate(&series(), 1000.0, day("2024-01-15"), day("2024-03-10")).unwrap();
    // February (10%) and March (5%): 1.10 * 1.05.
    assert!((result.factor - 1.155).abs() < 1e-12);
    assert_eq!(result.new_amount, 1155.0);
    assert_eq!(result.increase_percent, 15.5);
    assert_eq!(result.months, 2);
}

#[test]
fn the_same_month_means_no_change() {
    let result = accumulate(&series(), 1000.0, day("2024-02-01"), day("2024-02-28")).unwrap();
    assert_eq!(result.new_amount, 1000.0);
    assert_eq!(result.months, 0);
}

#[test]
fn invalid_requests_are_refused() {
    let s = series();
    assert_eq!(
        accumulate(&s, 0.0, day("2024-01-01"), day("2024-03-01")),
        Err(InflationError::InvalidAmount)
    );
    assert_eq!(
        accumulate(&s, 10.0, day("2024-03-01"), day("2024-01-01")),
        Err(InflationError::EndBeforeStart)
    );
    assert_eq!(
        accumulate(&s, 10.0, day("2024-01-01"), day("2024-04-01")),
        Err(InflationError::MissingMonth(day("2024-04-01")))
    );
}

#[test]
fn duplicate_months_and_bad_values_are_rejected() {
    assert!(
        InflationSeries::from_points(vec![(day("2024-01-31"), 1.0), (day("2024-01-15"), 2.0)])
            .is_err()
    );
    assert!(InflationSeries::from_points(vec![(day("2024-01-31"), f64::NAN)]).is_err());
    assert!(InflationSeries::from_points(vec![]).is_err());
}
