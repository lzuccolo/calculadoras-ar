use chrono::NaiveDate;

use ar_calculators::calc::{CalcError, update_rent};
use ar_calculators::series::IclSeries;

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

fn series() -> IclSeries {
    IclSeries::from_points(vec![
        (day("2024-01-01"), 10.0),
        (day("2024-01-02"), 10.5),
        (day("2024-04-01"), 12.0),
        (day("2024-07-01"), 15.0),
    ])
    .unwrap()
}

#[test]
fn the_rent_grows_by_the_ratio_of_the_two_index_values() {
    let result = update_rent(&series(), 100_000.0, day("2024-01-01"), day("2024-07-01")).unwrap();
    assert!((result.factor - 1.5).abs() < 1e-12);
    assert_eq!(result.new_rent, 150_000.0);
    assert_eq!(result.increase_percent, 50.0);
    assert_eq!((result.start_index, result.end_index), (10.0, 15.0));
}

#[test]
fn a_date_with_no_value_uses_the_latest_earlier_one_and_reports_it() {
    let result = update_rent(&series(), 100_000.0, day("2024-01-15"), day("2024-05-20")).unwrap();
    assert_eq!(result.start_date_used, day("2024-01-02"));
    assert_eq!(result.end_date_used, day("2024-04-01"));
    assert_eq!(result.new_rent, 114_285.71);
}

#[test]
fn the_new_rent_is_rounded_to_cents() {
    let result = update_rent(&series(), 1.0, day("2024-01-02"), day("2024-04-01")).unwrap();
    assert_eq!(result.new_rent, 1.14);
}

#[test]
fn the_same_day_changes_nothing() {
    let result = update_rent(&series(), 80_000.0, day("2024-04-01"), day("2024-04-01")).unwrap();
    assert_eq!(result.new_rent, 80_000.0);
    assert_eq!(result.increase_percent, 0.0);
}

#[test]
fn invalid_requests_are_rejected_with_a_reason() {
    let s = series();
    assert_eq!(
        update_rent(&s, 100.0, day("2024-07-01"), day("2024-01-01")).unwrap_err(),
        CalcError::EndBeforeStart
    );
    assert_eq!(
        update_rent(&s, 100.0, day("2023-12-31"), day("2024-04-01")).unwrap_err(),
        CalcError::NoIndexForStart
    );
    assert_eq!(
        update_rent(&s, 100.0, day("2024-01-01"), day("2024-07-02")).unwrap_err(),
        CalcError::EndAfterLastIndex
    );
    assert_eq!(
        update_rent(&s, 0.0, day("2024-01-01"), day("2024-04-01")).unwrap_err(),
        CalcError::InvalidRent
    );
    assert_eq!(
        update_rent(&s, f64::NAN, day("2024-01-01"), day("2024-04-01")).unwrap_err(),
        CalcError::InvalidRent
    );
}
