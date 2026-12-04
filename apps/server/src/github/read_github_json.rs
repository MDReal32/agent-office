use serde::de::DeserializeOwned;

use super::exceptions::github_unavailable::github_unavailable;
use crate::exceptions::http_exception::HttpException;

/// GitHub's answer read as `T`, or 502 when GitHub answered an error status or an unexpected shape.
pub async fn read_github_json<T: DeserializeOwned>(response: reqwest::Response) -> Result<T, HttpException> {
    let url = response.url().clone();
    if !response.status().is_success() {
        tracing::error!(status = %response.status(), %url, "GitHub answered an error");
        return Err(github_unavailable());
    }

    response.json::<T>().await.map_err(|error| {
        tracing::error!(%url, %error, "GitHub answered in an unexpected shape");
        github_unavailable()
    })
}
