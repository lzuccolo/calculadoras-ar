use chrono::NaiveDate;

use ar_calculators::page::{render_icl_page, robots_txt, sitemap_xml};
use ar_calculators::series::parse_icl;

const FIXTURE: &str = include_str!("fixtures/icl.json");

fn page() -> String {
    let series = parse_icl(FIXTURE).unwrap();
    let today = NaiveDate::from_ymd_opt(2026, 12, 19).unwrap();
    render_icl_page(&series, today)
}

#[test]
fn the_page_has_the_search_facing_basics() {
    let html = page();
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<html lang=\"es-AR\">"));
    assert!(html.contains("<title>Calculadora de actualización de alquiler por ICL"));
    assert!(html.contains("<meta name=\"description\""));
    assert_eq!(html.matches("<h1>").count(), 1);
}

#[test]
fn the_page_states_its_source_and_the_date_of_the_last_value() {
    let html = page();
    assert!(html.contains("Banco Central de la República Argentina"));
    assert!(
        html.contains("16/01/2027"),
        "the latest index date is shown in Argentine format"
    );
}

#[test]
fn the_page_embeds_every_index_value_as_json_for_the_browser() {
    let html = page();
    let start = html.find("const ICL = ").unwrap() + "const ICL = ".len();
    let end = start + html[start..].find(";\n").unwrap();
    let data: Vec<(String, f64)> = serde_json::from_str(&html[start..end]).unwrap();
    assert_eq!(data.len(), 78);
    assert_eq!(data[0].0, "2020-07-01");
    assert!((data.last().unwrap().1 - 39.19).abs() < 1e-9);
}

#[test]
fn the_page_has_a_worked_example_computed_by_the_generator() {
    let html = page();
    // 100000 * 39.19 / 1.0 over the fixture's whole range.
    assert!(
        html.contains("$3.919.000,00"),
        "worked example missing: {html}"
    );
}

#[test]
fn the_page_loads_nothing_from_other_sites_and_does_not_give_legal_advice() {
    let html = page();
    assert!(!html.contains("src=\"http"));
    assert!(!html.contains("href=\"http://"));
    assert!(html.contains("orientativo"));
}

#[test]
fn robots_allows_crawling() {
    assert!(robots_txt().contains("Allow: /"));
}

#[test]
fn sitemap_lists_the_page_with_its_last_modification_date() {
    let xml = sitemap_xml(NaiveDate::from_ymd_opt(2026, 12, 25).unwrap());
    assert!(xml.contains("<loc>https://lzuccolo.github.io/calculadoras-ar/</loc>"));
    assert!(xml.contains("<lastmod>2026-12-25</lastmod>"));
}

#[test]
fn robots_points_to_the_sitemap() {
    assert!(
        robots_txt().contains("Sitemap: https://lzuccolo.github.io/calculadoras-ar/sitemap.xml")
    );
}

#[test]
fn the_page_carries_the_search_console_verification_tag() {
    let html = page();
    assert!(html.contains(
        r#"<meta name="google-site-verification" content="V7zx-73fMhHhBW0CNuBRXIUAEJNjrvr_LFVbdT-txaQ" />"#
    ));
}
