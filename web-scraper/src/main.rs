mod fetcher;
mod models;
mod parser;

use url::Url;

use crate::fetcher::*;
use crate::models::*;
use crate::parser::*;

fn validate_args(args: &[String]) -> Result<(), ScraperError> {
    match args.len() {
        1 => Err(ScraperError::NoURL),
        2 => Ok(()),
        _ => Err(ScraperError::Usage),
    }
}

fn get_url(args: &[String]) -> Result<Url, ScraperError> {
    validate_args(args)?;
    let url = Url::parse(&args[1]).map_err(|_| ScraperError::InvalidURL)?;
    Ok(url)
}

async fn run(args: &[String]) -> Result<(), ScraperError> {
    let url = get_url(args)?;
    let page = fetch_page(&url).await?;
    parse_page(&page, &url);
    Ok(())
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();

    if let Err(error) = run(&args).await {
        eprintln!("Error: {error}");
    }
}


