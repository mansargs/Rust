#[derive(Debug)]
pub enum ScraperError {
    Usage,
    NoURL,
    InvalidURL,
    NetworkFailure,
    NotFound,
    InternalServerError,
}

impl std::fmt::Display for ScraperError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScraperError::Usage => write!(f, "Usage ./web-scraper <URL>"),
            ScraperError::NoURL => write!(f, "URL is required"),
            ScraperError::InvalidURL => write!(f, "Invalid URL"),
            ScraperError::NetworkFailure => write!(f, "Network failure"),
            ScraperError::NotFound => write!(f, "Page not found"),
            ScraperError::InternalServerError => write!(f, "Internal server error"),
        }
    }
}

impl std::error::Error for ScraperError {}
