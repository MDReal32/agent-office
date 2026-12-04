use super::constants::{
    ENTERPRISE_API_PATH, GITHUB_ACCESS_TOKEN_PATH, GITHUB_AUTHORIZE_PATH, GITHUB_COM_API_URL, GITHUB_COM_HOST,
};
use super::github_endpoints::GithubEndpoints;

/// github.com's endpoints, or a GitHub Enterprise Server's on its own host.
pub fn build_github_endpoints(host: &str) -> GithubEndpoints {
    let web_url = format!("https://{host}");
    let api_url = if host == GITHUB_COM_HOST {
        GITHUB_COM_API_URL.to_owned()
    } else {
        format!("{web_url}{ENTERPRISE_API_PATH}")
    };

    GithubEndpoints {
        authorize_url: format!("{web_url}{GITHUB_AUTHORIZE_PATH}"),
        access_token_url: format!("{web_url}{GITHUB_ACCESS_TOKEN_PATH}"),
        api_url,
    }
}

#[cfg(test)]
mod tests {
    use super::build_github_endpoints;

    #[test]
    fn uses_github_com_api_host_and_an_enterprise_server_own_path() {
        assert_eq!(build_github_endpoints("github.com").api_url, "https://api.github.com");
        let enterprise = build_github_endpoints("github.example.com");
        assert_eq!(enterprise.api_url, "https://github.example.com/api/v3");
        assert_eq!(
            enterprise.authorize_url,
            "https://github.example.com/login/oauth/authorize"
        );
    }
}
