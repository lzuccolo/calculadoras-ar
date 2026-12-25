use std::path::PathBuf;
use std::process::ExitCode;

use ar_calculators::bcra::{fetch_icl, fetch_inflation};
use ar_calculators::error::Result;
use ar_calculators::inflation::parse_inflation;
use ar_calculators::page::{render_icl_page, render_inflation_page, robots_txt, sitemap_xml};
use ar_calculators::series::parse_icl;
use chrono::{Days, FixedOffset, Utc};

#[tokio::main]
async fn main() -> ExitCode {
    let out = flag_value("--out").unwrap_or_else(|| "site".to_owned());
    match run(PathBuf::from(out)).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Fails without writing anything if the data cannot be read, so a broken run never replaces
/// a good site with a stale or partial one.
async fn run(out: PathBuf) -> Result<()> {
    // Argentina is UTC-3 all year, so the page shows the local date even late at night.
    let argentina = FixedOffset::west_opt(3 * 3600).expect("valid offset");
    let today = Utc::now().with_timezone(&argentina).date_naive();
    let until = today.checked_add_days(Days::new(60)).unwrap_or(today);
    let series = parse_icl(&fetch_icl(until).await?)?;
    let inflation = parse_inflation(&fetch_inflation(today).await?)?;
    let html = render_icl_page(&series, today);
    let inflation_html = render_inflation_page(&inflation, today);
    let inflation_dir = out.join("ajuste-por-inflacion");
    tokio::fs::create_dir_all(&inflation_dir).await?;
    tokio::fs::write(out.join("index.html"), html).await?;
    tokio::fs::write(inflation_dir.join("index.html"), inflation_html).await?;
    tokio::fs::write(out.join("robots.txt"), robots_txt()).await?;
    tokio::fs::write(out.join("sitemap.xml"), sitemap_xml(today)).await?;
    println!(
        "wrote {} ICL values up to {} and {} inflation months up to {} to {}",
        series.len(),
        series.last().0,
        inflation.len(),
        inflation.last().0,
        out.display()
    );
    Ok(())
}

fn flag_value(name: &str) -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == name {
            return args.next();
        }
    }
    None
}
