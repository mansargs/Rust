use crate::models::ScraperError;

pub async fn fetch_page(url: &url::Url) -> Result<String, ScraperError> {
    let response = reqwest::get(url.clone())
        .await
        .map_err(|_| ScraperError::NetworkFailure)?;
    let status = response.status();
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(ScraperError::NotFound);
    }
    if status.is_server_error() {
        return Err(ScraperError::InternalServerError);
    }
    let body = response
        .text()
        .await
        .map_err(|_| ScraperError::NetworkFailure)?;
    Ok(body)
}
