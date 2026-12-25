use std::collections::BTreeMap;

use chrono::{Datelike, Months, NaiveDate};

use crate::error::{Error, Result};
use crate::series::parse_points;

/// Monthly consumer-price variation in percent, keyed by the first day of each month.
#[derive(Debug, Clone, PartialEq)]
pub struct InflationSeries {
    months: BTreeMap<NaiveDate, f64>,
}

fn month_start(date: NaiveDate) -> NaiveDate {
    date.with_day(1).expect("day 1 always exists")
}

impl InflationSeries {
    pub fn from_points(points: Vec<(NaiveDate, f64)>) -> Result<Self> {
        if points.is_empty() {
            return Err(Error::Empty);
        }
        let mut months = BTreeMap::new();
        for (date, value) in points {
            if !value.is_finite() || value <= -100.0 {
                return Err(Error::BadValue(value));
            }
            let key = month_start(date);
            if months.insert(key, value).is_some() {
                return Err(Error::Duplicate(key));
            }
        }
        Ok(Self { months })
    }

    pub fn len(&self) -> usize {
        self.months.len()
    }

    pub fn is_empty(&self) -> bool {
        self.months.is_empty()
    }

    pub fn first(&self) -> (NaiveDate, f64) {
        let (m, v) = self.months.iter().next().expect("series is never empty");
        (*m, *v)
    }

    pub fn last(&self) -> (NaiveDate, f64) {
        let (m, v) = self
            .months
            .iter()
            .next_back()
            .expect("series is never empty");
        (*m, *v)
    }

    pub fn iter(&self) -> impl Iterator<Item = (NaiveDate, f64)> + '_ {
        self.months.iter().map(|(m, v)| (*m, *v))
    }
}

/// Reads a BCRA `estadisticas/v4.0/monetarias/27` (monthly inflation) response.
pub fn parse_inflation(body: &str) -> Result<InflationSeries> {
    InflationSeries::from_points(parse_points(body)?)
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum InflationError {
    #[error("the amount must be a positive number")]
    InvalidAmount,
    #[error("the end month is before the start month")]
    EndBeforeStart,
    #[error("there is no published inflation value for {0}")]
    MissingMonth(NaiveDate),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Accumulated {
    pub factor: f64,
    pub new_amount: f64,
    pub increase_percent: f64,
    /// Number of monthly variations that were compounded.
    pub months: u32,
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Compounds the monthly variations of every month after the start month, up to and including
/// the end month. The same month on both ends means no change.
pub fn accumulate(
    series: &InflationSeries,
    amount: f64,
    start: NaiveDate,
    end: NaiveDate,
) -> std::result::Result<Accumulated, InflationError> {
    if !amount.is_finite() || amount <= 0.0 {
        return Err(InflationError::InvalidAmount);
    }
    let (start, end) = (month_start(start), month_start(end));
    if end < start {
        return Err(InflationError::EndBeforeStart);
    }
    let mut factor = 1.0;
    let mut months = 0;
    let mut month = start;
    while month < end {
        month = month
            .checked_add_months(Months::new(1))
            .expect("dates stay in range");
        let value = series
            .months
            .get(&month)
            .ok_or(InflationError::MissingMonth(month))?;
        factor *= 1.0 + value / 100.0;
        months += 1;
    }
    Ok(Accumulated {
        factor,
        new_amount: round2(amount * factor),
        increase_percent: round2((factor - 1.0) * 100.0),
        months,
    })
}
