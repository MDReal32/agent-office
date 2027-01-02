use axum::http::StatusCode;
use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use url::Url;

use super::build_github_authorize_url::build_github_authorize_url;
use super::build_github_endpoints::build_github_endpoints;
use super::constants::{ACTIVE_MEMBERSHIP_STATE, GITHUB_API_VERSION, GITHUB_REQUEST_TIMEOUT, GITHUB_USER_AGENT};
use super::exceptions::github_unavailable::github_unavailable;
use super::failed_github_request::failed_github_request as failed_request;
use super::github_access_token_response::GithubAccessTokenResponse;
use super::github_authorize_request::GithubAuthorizeRequest;
use super::github_code_exchange::GithubCodeExchange;
use super::github_endpoints::GithubEndpoints;
use super::github_org_membership::GithubOrgMembership;
use super::github_user::GithubUser;
use super::read_github_json::read_github_json;
use crate::exceptions::http_exception::HttpException;

/// The office's calls to GitHub. A timeout or a network failure answers 502, so a slow or unreachable
/// GitHub fails the sign-in quickly.
#[derive(Debug, Clone)]
pub struct GithubService {
    client: reqwest::Client,
    endpoints: GithubEndpoints,
}

impl GithubService {
    pub fn new(github_host: &str) -> Result<Self, reqwest::Error> {
        Self::with_endpoints(build_github_endpoints(github_host))
    }

    /// A GitHub at other endpoints, such as the tests' stand-in.
    pub fn with_endpoints(endpoints: GithubEndpoints) -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(GITHUB_REQUEST_TIMEOUT)
            .user_agent(GITHUB_USER_AGENT)
            .build()?;

        Ok(Self { client, endpoints })
    }

    pub fn build_authorize_url(&self, request: &GithubAuthorizeRequest) -> Result<String, HttpException> {
        build_github_authorize_url(&self.endpoints.authorize_url, request).ok_or_else(github_unavailable)
    }

    /// Answers None when GitHub refuses the code, such as one already used, expired or issued for
    /// another redirect URI or code verifier.
    pub async fn exchange_code(&self, exchange: &GithubCodeExchange<'_>) -> Result<Option<String>, HttpException> {
        let response = self
            .client
            .post(&self.endpoints.access_token_url)
            .header(ACCEPT, "application/json")
            .json(exchange)
            .send()
            .await
            .map_err(|error| failed_request("exchanging the sign-in code", &error))?;

        Ok(match read_github_json(response).await? {
            GithubAccessTokenResponse::Granted { access_token } if !access_token.is_empty() => Some(access_token),
            GithubAccessTokenResponse::Granted { .. } | GithubAccessTokenResponse::Refused { .. } => None,
        })
    }

    pub async fn find_user(&self, access_token: &str) -> Result<GithubUser, HttpException> {
        let response = self
            .api_request(self.api_url(&["user"])?, access_token)
            .send()
            .await
            .map_err(|error| failed_request("reading the user", &error))?;

        read_github_json(response).await
    }

    /// GitHub answers 404 for someone outside the organization. Reading another member's membership
    /// needs the GitHub App's "Members" organization permission, read-only, and the App installed on
    /// the organization.
    pub async fn is_active_org_member(&self, access_token: &str, org: &str) -> Result<bool, HttpException> {
        let url = self.api_url(&["user", "memberships", "orgs", org])?;
        let response = self
            .api_request(url, access_token)
            .send()
            .await
            .map_err(|error| failed_request("reading the membership", &error))?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(false);
        }
        let membership: GithubOrgMembership = read_github_json(response).await?;

        Ok(membership.state == ACTIVE_MEMBERSHIP_STATE)
    }

    fn api_url(&self, segments: &[&str]) -> Result<Url, HttpException> {
        let mut url = Url::parse(&self.endpoints.api_url).map_err(|_| github_unavailable())?;
        url.path_segments_mut()
            .map_err(|()| github_unavailable())?
            .pop_if_empty()
            .extend(segments);

        Ok(url)
    }

    fn api_request(&self, url: Url, access_token: &str) -> reqwest::RequestBuilder {
        self.client
            .get(url)
            .header(ACCEPT, "application/vnd.github+json")
            .header(AUTHORIZATION, format!("Bearer {access_token}"))
            .header(USER_AGENT, GITHUB_USER_AGENT)
            .header("X-GitHub-Api-Version", GITHUB_API_VERSION)
    }
}
