use std::time::Duration;

use chrono::NaiveDate;

use crate::error::{Error, Result};

const API: &str = "https://api.bcra.gob.ar/estadisticas/v4.0/monetarias";
const ICL_VARIABLE: u32 = 40;
const INFLATION_VARIABLE: u32 = 27;
/// Request start for the ICL; the first published value is 2020-07-01 (index 1).
const SERIES_START: &str = "2020-06-30";

/// Downloads every ICL value up to `until`. One request is enough while the series fits the
/// page size; a longer series is reported as truncated by the parser instead of served partial.
pub async fn fetch_icl(until: NaiveDate) -> Result<String> {
    fetch_variable(ICL_VARIABLE, SERIES_START, until).await
}

/// Downloads the monthly inflation variations (variable 27) up to `until`.
pub async fn fetch_inflation(until: NaiveDate) -> Result<String> {
    fetch_variable(INFLATION_VARIABLE, "2020-01-01", until).await
}

async fn fetch_variable(variable: u32, since: &str, until: NaiveDate) -> Result<String> {
    let http = reqwest::Client::builder()
        .user_agent("ar-calculators/0.1")
        .timeout(Duration::from_secs(30))
        .build()?;
    let url = format!("{API}/{variable}");
    let mut last = None;
    for attempt in 0..3u32 {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_millis(500 * 2u64.pow(attempt))).await;
        }
        let sent = http
            .get(&url)
            .query(&[
                ("desde", since.to_owned()),
                ("hasta", until.format("%Y-%m-%d").to_string()),
                ("limit", "3000".to_owned()),
            ])
            .send()
            .await;
        match sent {
            Ok(resp) if resp.status().is_success() => return Ok(resp.text().await?),
            Ok(resp) if resp.status().is_server_error() => {
                last = Some(Error::BadStatus {
                    status: resp.status().as_u16(),
                    message: "server error".into(),
                });
            }
            Ok(resp) => {
                return Err(Error::BadStatus {
                    status: resp.status().as_u16(),
                    message: resp
                        .text()
                        .await
                        .unwrap_or_default()
                        .chars()
                        .take(200)
                        .collect(),
                });
            }
            Err(err) => last = Some(err.into()),
        }
    }
    Err(last.expect("at least one attempt ran"))
}
