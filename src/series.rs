use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::Deserialize;

use crate::error::{Error, Result};

/// Daily ICL (Índice para Contratos de Locación) values, ascending by date.
#[derive(Debug, Clone, PartialEq)]
pub struct IclSeries {
    points: BTreeMap<NaiveDate, f64>,
}

impl IclSeries {
    pub fn from_points(points: Vec<(NaiveDate, f64)>) -> Result<Self> {
        if points.is_empty() {
            return Err(Error::Empty);
        }
        let mut map = BTreeMap::new();
        for (date, value) in points {
            if !value.is_finite() || value <= 0.0 {
                return Err(Error::BadValue(value));
            }
            if map.insert(date, value).is_some() {
                return Err(Error::Duplicate(date));
            }
        }
        Ok(Self { points: map })
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn first(&self) -> (NaiveDate, f64) {
        let (date, value) = self.points.iter().next().expect("series is never empty");
        (*date, *value)
    }

    pub fn last(&self) -> (NaiveDate, f64) {
        let (date, value) = self
            .points
            .iter()
            .next_back()
            .expect("series is never empty");
        (*date, *value)
    }

    /// The value on `date`, or the latest earlier one.
    pub fn on_or_before(&self, date: NaiveDate) -> Option<(NaiveDate, f64)> {
        self.points
            .range(..=date)
            .next_back()
            .map(|(d, v)| (*d, *v))
    }

    pub fn iter(&self) -> impl Iterator<Item = (NaiveDate, f64)> + '_ {
        self.points.iter().map(|(d, v)| (*d, *v))
    }
}

#[derive(Deserialize)]
struct Response {
    status: u16,
    #[serde(default, rename = "errorMessages")]
    error_messages: Vec<String>,
    metadata: Option<Metadata>,
    #[serde(default)]
    results: Vec<Variable>,
}

#[derive(Deserialize)]
struct Metadata {
    resultset: ResultSet,
}

#[derive(Deserialize)]
struct ResultSet {
    count: usize,
}

#[derive(Deserialize)]
struct Variable {
    detalle: Vec<Point>,
}

#[derive(Deserialize)]
struct Point {
    fecha: String,
    valor: f64,
}

/// Reads a BCRA `estadisticas/v4.0/monetarias/40` response.
pub fn parse_icl(body: &str) -> Result<IclSeries> {
    IclSeries::from_points(parse_points(body)?)
}

/// Reads the dated values of any BCRA `monetarias` variable, refusing truncated responses.
pub(crate) fn parse_points(body: &str) -> Result<Vec<(NaiveDate, f64)>> {
    let response: Response = serde_json::from_str(body)?;
    if response.status != 200 {
        return Err(Error::BadStatus {
            status: response.status,
            message: response.error_messages.join("; "),
        });
    }
    let detail = response
        .results
        .into_iter()
        .next()
        .map(|variable| variable.detalle)
        .unwrap_or_default();
    if let Some(metadata) = response.metadata
        && detail.len() != metadata.resultset.count
    {
        return Err(Error::Truncated {
            expected: metadata.resultset.count,
            got: detail.len(),
        });
    }
    detail
        .into_iter()
        .map(|point| {
            let date = NaiveDate::parse_from_str(&point.fecha, "%Y-%m-%d")
                .map_err(|_| Error::BadDate(point.fecha.clone()))?;
            Ok((date, point.valor))
        })
        .collect()
}
