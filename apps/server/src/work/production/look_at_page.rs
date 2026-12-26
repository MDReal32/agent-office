use reqwest::Client;

use super::constants::PAGE_TIMEOUT;
use super::page_state::PageState;

/// Looks whether a product answers. A page that asks for a sign-in or isn't there still comes from a
/// server that runs, so only a server's own error or silence counts as down.
pub async fn look_at_page(http: &Client, url: &str, line_check_url: &str) -> PageState {
    match http.get(url).timeout(PAGE_TIMEOUT).send().await {
        Ok(response) if response.status().is_server_error() => {
            PageState::Down(format!("it answers with error {}", response.status().as_u16()))
        }
        Ok(_) => PageState::Up,
        Err(error) => {
            tracing::debug!(error = %error.without_url(), "a product doesn't answer");
            if is_online(http, line_check_url).await {
                PageState::Down("it doesn't answer".to_owned())
            } else {
                PageState::Unknown
            }
        }
    }
}

async fn is_online(http: &Client, line_check_url: &str) -> bool {
    http.head(line_check_url).timeout(PAGE_TIMEOUT).send().await.is_ok()
}

#[cfg(test)]
mod tests {
    use axum::Router;
    use axum::http::StatusCode;
    use axum::routing::get;
    use reqwest::Client;

    use super::look_at_page;
    use crate::work::production::page_state::PageState;

    const NOBODY: &str = "http://127.0.0.1:1";

    async fn serve() -> String {
        let pages = Router::new()
            .route("/", get(|| async { "hello" }))
            .route("/private", get(|| async { StatusCode::UNAUTHORIZED }))
            .route("/broken", get(|| async { StatusCode::BAD_GATEWAY }));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, pages).await.unwrap() });

        format!("http://{address}")
    }

    #[tokio::test]
    async fn tells_a_broken_product_from_one_that_refuses_and_from_no_connection() {
        let (http, site) = (Client::new(), serve().await);
        let look = |url: String, line: String| {
            let http = http.clone();
            async move { look_at_page(&http, &url, &line).await }
        };

        assert_eq!(look(format!("{site}/"), site.clone()).await, PageState::Up);
        assert_eq!(look(format!("{site}/private"), site.clone()).await, PageState::Up);
        assert_eq!(
            look(format!("{site}/broken"), site.clone()).await,
            PageState::Down("it answers with error 502".to_owned())
        );
        assert_eq!(
            look(NOBODY.to_owned(), site.clone()).await,
            PageState::Down("it doesn't answer".to_owned())
        );
        assert_eq!(look(NOBODY.to_owned(), NOBODY.to_owned()).await, PageState::Unknown);
    }
}
