/// Where a GitHub host takes the sign-in and answers its API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GithubEndpoints {
    pub authorize_url: String,
    pub access_token_url: String,
    pub api_url: String,
}
