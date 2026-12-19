use chrono::NaiveDate;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the BCRA response is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("the BCRA answered with status {status}: {message}")]
    BadStatus { status: u16, message: String },
    #[error("the BCRA response has no index values")]
    Empty,
    #[error("the BCRA response is incomplete: {expected} values announced, {got} received")]
    Truncated { expected: usize, got: usize },
    #[error("invalid date `{0}` in the BCRA response")]
    BadDate(String),
    #[error("invalid index value {0} in the BCRA response")]
    BadValue(f64),
    #[error("two index values for {0}")]
    Duplicate(NaiveDate),
    #[error("request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
