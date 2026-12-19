use chrono::NaiveDate;

use ar_calculators::series::{IclSeries, parse_icl};

const FIXTURE: &str = include_str!("fixtures/icl.json");

fn day(text: &str) -> NaiveDate {
    NaiveDate::parse_from_str(text, "%Y-%m-%d").unwrap()
}

#[test]
fn the_real_bcra_response_is_parsed_in_ascending_order() {
    let series = parse_icl(FIXTURE).unwrap();
    assert_eq!(series.len(), 78);
    assert_eq!(series.first().0, day("2020-07-01"));
    assert_eq!(series.first().1, 1.0);
    assert_eq!(series.last().0, day("2027-01-16"));
    assert!((series.last().1 - 39.19).abs() < 1e-9);
}

#[test]
fn a_date_without_a_value_uses_the_latest_earlier_one() {
    let series = parse_icl(FIXTURE).unwrap();
    // The fixture has a gap between 2020-08-xx and 2026-12-xx.
    let (used, _) = series.on_or_before(day("2023-05-05")).unwrap();
    assert!(used <= day("2023-05-05"));
    assert_eq!(
        series.on_or_before(day("2027-01-16")).unwrap().0,
        day("2027-01-16")
    );
}

#[test]
fn a_date_before_the_first_value_has_no_index() {
    let series = parse_icl(FIXTURE).unwrap();
    assert!(series.on_or_before(day("2020-06-30")).is_none());
}

#[test]
fn a_response_that_is_not_status_200_is_an_error() {
    let body =
        r#"{"status":410,"errorMessages":["Método correspondiente a la v3 ha sido deprecado."]}"#;
    assert!(parse_icl(body).is_err());
}

#[test]
fn an_empty_or_truncated_series_is_an_error() {
    let empty = r#"{"status":200,"metadata":{"resultset":{"count":0,"offset":0,"limit":3000}},"results":[{"idVariable":40,"detalle":[]}]}"#;
    assert!(parse_icl(empty).is_err());
    let truncated = r#"{"status":200,"metadata":{"resultset":{"count":5,"offset":0,"limit":3000}},"results":[{"idVariable":40,"detalle":[{"fecha":"2020-07-01","valor":1.0}]}]}"#;
    assert!(
        parse_icl(truncated).is_err(),
        "count says 5 but only 1 value came back"
    );
}

#[test]
fn values_must_be_positive_and_dates_valid() {
    let zero = r#"{"status":200,"metadata":{"resultset":{"count":1,"offset":0,"limit":3000}},"results":[{"idVariable":40,"detalle":[{"fecha":"2020-07-01","valor":0.0}]}]}"#;
    assert!(parse_icl(zero).is_err());
    let bad_date = r#"{"status":200,"metadata":{"resultset":{"count":1,"offset":0,"limit":3000}},"results":[{"idVariable":40,"detalle":[{"fecha":"01/07/2020","valor":1.0}]}]}"#;
    assert!(parse_icl(bad_date).is_err());
}

#[test]
fn a_series_can_be_built_from_points_and_rejects_duplicates() {
    let ok =
        IclSeries::from_points(vec![(day("2020-07-02"), 1.1), (day("2020-07-01"), 1.0)]).unwrap();
    assert_eq!(ok.first().0, day("2020-07-01"));
    assert!(
        IclSeries::from_points(vec![(day("2020-07-01"), 1.0), (day("2020-07-01"), 1.1)]).is_err()
    );
}
