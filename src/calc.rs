use chrono::NaiveDate;

use crate::series::IclSeries;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CalcError {
    #[error("the rent must be a positive number")]
    InvalidRent,
    #[error("the update date is before the start date")]
    EndBeforeStart,
    #[error("there is no index value on or before the start date")]
    NoIndexForStart,
    #[error("the update date is after the last published index value")]
    EndAfterLastIndex,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RentUpdate {
    pub factor: f64,
    pub new_rent: f64,
    pub increase_percent: f64,
    pub start_date_used: NaiveDate,
    pub end_date_used: NaiveDate,
    pub start_index: f64,
    pub end_index: f64,
}

fn round2(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// New rent = rent × ICL(end) / ICL(start). A date without a value uses the latest earlier one.
pub fn update_rent(
    series: &IclSeries,
    rent: f64,
    start: NaiveDate,
    end: NaiveDate,
) -> Result<RentUpdate, CalcError> {
    if !rent.is_finite() || rent <= 0.0 {
        return Err(CalcError::InvalidRent);
    }
    if end < start {
        return Err(CalcError::EndBeforeStart);
    }
    if end > series.last().0 {
        return Err(CalcError::EndAfterLastIndex);
    }
    let (start_date_used, start_index) = series
        .on_or_before(start)
        .ok_or(CalcError::NoIndexForStart)?;
    let (end_date_used, end_index) = series.on_or_before(end).ok_or(CalcError::NoIndexForStart)?;
    let factor = end_index / start_index;
    Ok(RentUpdate {
        factor,
        new_rent: round2(rent * factor),
        increase_percent: round2((factor - 1.0) * 100.0),
        start_date_used,
        end_date_used,
        start_index,
        end_index,
    })
}
