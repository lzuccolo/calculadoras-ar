use chrono::NaiveDate;

use crate::calc::update_rent;
use crate::series::IclSeries;

const TEMPLATE: &str = include_str!("page/icl.html");

const EXAMPLE_RENT: f64 = 100_000.0;

const SITE_URL: &str = "https://lzuccolo.github.io/calculadoras-ar/";

pub fn robots_txt() -> String {
    format!("User-agent: *\nAllow: /\n\nSitemap: {SITE_URL}sitemap.xml\n")
}

/// Sitemap with the single calculator page; `lastmod` is the generation date.
pub fn sitemap_xml(today: NaiveDate) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  \
<url>\n    <loc>{SITE_URL}</loc>\n    <lastmod>{}</lastmod>\n  </url>\n</urlset>\n",
        today.format("%Y-%m-%d")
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
        .replace("{{GENERATED}}", &date(today))
}
