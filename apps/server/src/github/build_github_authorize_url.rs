use url::Url;

use super::github_authorize_request::GithubAuthorizeRequest;

/// GitHub's sign-in page for this request, with a PKCE challenge GitHub checks the code's exchange
/// against.
pub fn build_github_authorize_url(authorize_url: &str, request: &GithubAuthorizeRequest) -> Option<String> {
    let mut url = Url::parse(authorize_url).ok()?;
    url.query_pairs_mut()
        .append_pair("client_id", request.client_id)
        .append_pair("redirect_uri", request.redirect_uri)
        .append_pair("state", request.state)
        .append_pair("code_challenge", request.code_challenge)
        .append_pair("code_challenge_method", "S256");

    Some(url.to_string())
}

#[cfg(test)]
mod tests {
    use url::Url;

    use super::build_github_authorize_url;
    use crate::github::github_authorize_request::GithubAuthorizeRequest;

    #[test]
    fn asks_for_an_s256_challenge_and_the_way_back() {
        let request = GithubAuthorizeRequest {
            client_id: "Iv1.app",
            redirect_uri: "http://localhost:3500/ooauth2/callback/github",
            state: "a-state",
            code_challenge: "a-challenge",
        };

        let url =
            Url::parse(&build_github_authorize_url("https://github.com/login/oauth/authorize", &request).unwrap())
                .unwrap();

        let query: Vec<(String, String)> = url.query_pairs().into_owned().collect();
        assert!(query.contains(&("code_challenge_method".to_owned(), "S256".to_owned())));
        assert!(query.contains(&(
            "redirect_uri".to_owned(),
            "http://localhost:3500/ooauth2/callback/github".to_owned()
        )));
    }
}
