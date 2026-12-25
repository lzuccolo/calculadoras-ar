use chrono::{Datelike, NaiveDate};

use crate::calc::update_rent;
use crate::inflation::{InflationSeries, accumulate};
use crate::series::IclSeries;

const TEMPLATE: &str = include_str!("page/icl.html");

const EXAMPLE_RENT: f64 = 100_000.0;

const SITE_URL: &str = "https://lzuccolo.github.io/calculadoras-ar/";

pub fn robots_txt() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {SITE_URL}sitemap.xml\n")
}

/// Sitemap with both calculator pages; `lastmod` is the generation date.
pub fn sitemap_xml(today: NaiveDate) -> String {
    let lastmod = today.format("%Y-%m-%d");
    let urls: String = ["", INFLATION_PATH]
        .iter()
        .map(|path| {
            format!("  <url>\n    <loc>{SITE_URL}{path}</loc>\n    <lastmod>{lastmod}</lastmod>\n  </url>\n")
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{urls}</urlset>\n"
    )
}

/// Argentine money format: `$3.919.000,00`.
pub fn money(value: f64) -> String {
    let cents = (value * 100.0).round() as i64;
    let (whole, frac) = (cents / 100, cents % 100);
    let digits = whole.to_string();
    let mut grouped = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(ch);
    }
    format!("${grouped},{frac:02}")
}

/// Argentine date format: `16/01/2027`.
pub fn date(value: NaiveDate) -> String {
    value.format("%d/%m/%Y").to_string()
}

/// The ICL calculator page. The browser does the calculation with the embedded values; the
/// worked example is computed here with the same formula.
pub fn render_icl_page(series: &IclSeries, today: NaiveDate) -> String {
    let (first_date, _) = series.first();
    let (last_date, last_value) = series.last();
    let example = update_rent(series, EXAMPLE_RENT, first_date, last_date)
        .expect("the full range of the series is always a valid request");
    let data: Vec<(String, f64)> = series
        .iter()
        .map(|(d, v)| (d.format("%Y-%m-%d").to_string(), v))
        .collect();
    let data_json = serde_json::to_string(&data).expect("numbers and dates always serialize");
    TEMPLATE
        .replace("{{DATA}}", &data_json)
        .replace("{{FIRST_ISO}}", &first_date.format("%Y-%m-%d").to_string())
        .replace("{{LAST_ISO}}", &last_date.format("%Y-%m-%d").to_string())
        .replace("{{LAST_DATE}}", &date(last_date))
        .replace(
            "{{LAST_VALUE}}",
            &format!("{last_value:.2}").replace('.', ","),
        )
        .replace("{{FIRST_DATE}}", &date(first_date))
        .replace("{{EXAMPLE_RENT}}", &money(EXAMPLE_RENT))
        .replace("{{EXAMPLE_NEW}}", &money(example.new_rent))
        .replace("{{CANONICAL}}", SITE_URL)
        .replace("{{GENERATED}}", &date(today))
}

const INFLATION_TEMPLATE: &str = include_str!("page/inflation.html");
const INFLATION_PATH: &str = "ajuste-por-inflacion/";

const MONTH_NAMES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// `noviembre de 2026`.
pub fn month_name(value: NaiveDate) -> String {
    format!(
        "{} de {}",
        MONTH_NAMES[value.month0() as usize],
        value.year()
    )
}

/// The inflation calculator page, same approach as the ICL page: the browser compounds the
/// embedded monthly values and the worked example is computed here with the same rule.
pub fn render_inflation_page(series: &InflationSeries, today: NaiveDate) -> String {
    let (first_month, _) = series.first();
    let (last_month, last_value) = series.last();
    let example = accumulate(series, EXAMPLE_RENT, first_month, last_month)
        .expect("the full range of the series is always a valid request");
    let data: Vec<(String, f64)> = series
        .iter()
        .map(|(m, v)| (m.format("%Y-%m").to_string(), v))
        .collect();
    let data_json = serde_json::to_string(&data).expect("numbers and dates always serialize");
    INFLATION_TEMPLATE
        .replace("{{DATA}}", &data_json)
        .replace(
            "{{FIRST_MONTH_ISO}}",
            &first_month.format("%Y-%m").to_string(),
        )
        .replace(
            "{{LAST_MONTH_ISO}}",
            &last_month.format("%Y-%m").to_string(),
        )
        .replace("{{FIRST_MONTH_NAME}}", &month_name(first_month))
        .replace("{{LAST_MONTH_NAME}}", &month_name(last_month))
        .replace("{{LAST_MONTH}}", &month_name(last_month))
        .replace(
            "{{LAST_VALUE}}",
            &format!("{last_value:.1}").replace('.', ","),
        )
        .replace("{{EXAMPLE_AMOUNT}}", &money(EXAMPLE_RENT))
        .replace("{{EXAMPLE_NEW}}", &money(example.new_amount))
        .replace("{{EXAMPLE_MONTHS}}", &example.months.to_string())
        .replace(
            "{{EXAMPLE_PERCENT}}",
            &format!("{:.2}", example.increase_percent).replace('.', ","),
        )
        .replace("{{CANONICAL}}", &format!("{SITE_URL}{INFLATION_PATH}"))
        .replace("{{GENERATED}}", &date(today))
}
