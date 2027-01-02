use std::sync::Arc;

use axum::http::HeaderMap;

use super::access_tokens_service::AccessTokensService;
use super::build_code_challenge::build_code_challenge;
use super::constants::FOUNDER_DESK_PREFIX;
use super::exceptions::github_account_refused::github_account_refused;
use super::exceptions::github_sign_in_not_configured::github_sign_in_not_configured;
use super::exceptions::invalid_github_sign_in::invalid_github_sign_in;
use super::find_callback_url::find_callback_url;
use super::github_sign_in_start::GithubSignInStart;
use super::github_sign_ins_service::GithubSignInsService;
use super::github_token_dto::GithubTokenDto;
use super::office_session::OfficeSession;
use super::superadmin_service::SuperadminService;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::github::entrance::Entrance;
use crate::github::github_app::GithubApp;
use crate::github::github_authorize_request::GithubAuthorizeRequest;
use crate::github::github_code_exchange::GithubCodeExchange;
use crate::github::github_service::GithubService;

/// Signing in with the workspace's GitHub App, then issuing the office's own access token.
#[derive(Debug)]
pub struct AuthService {
    pub access_tokens: Arc<AccessTokensService>,
    pub github_sign_ins: Arc<GithubSignInsService>,
    pub github: Arc<GithubService>,
    pub superadmin: Arc<SuperadminService>,
    pub github_app: Option<GithubApp>,
}

impl AuthService {
    /// The code verifier stays on the server: only its challenge goes to GitHub, and the page gets
    /// back the state alone, to check against the one GitHub returns, at the address `headers` say it is
    /// open at.
    pub fn start_github_sign_in(&self, headers: &HeaderMap) -> Result<GithubSignInStart, HttpException> {
        let app = self.github_app()?;
        let callback_url = find_callback_url(headers, &app.redirect_uri);
        let (state, code_verifier) = self
            .github_sign_ins
            .open(&callback_url)
            .map_err(internal_server_error)?;
        let url = self.github.build_authorize_url(&GithubAuthorizeRequest {
            client_id: &app.client_id,
            redirect_uri: &callback_url,
            state: &state,
            code_challenge: &build_code_challenge(&code_verifier),
        })?;

        Ok(GithubSignInStart { url, state })
    }

    /// The GitHub access token is used for these reads only and never stored: whether the founder may
    /// enter, and their login, which names their desk. The first person
    /// ever to sign in becomes the office's superadmin.
    pub async fn finish_github_sign_in(&self, dto: &GithubTokenDto) -> Result<OfficeSession, HttpException> {
        let app = self.github_app()?;
        let sign_in = self
            .github_sign_ins
            .consume(&dto.state)
            .ok_or_else(invalid_github_sign_in)?;
        let github_access_token = self
            .github
            .exchange_code(&GithubCodeExchange {
                client_id: &app.client_id,
                client_secret: &app.client_secret,
                code: &dto.code,
                redirect_uri: &sign_in.callback_url,
                code_verifier: &sign_in.code_verifier,
            })
            .await?
            .ok_or_else(invalid_github_sign_in)?;
        if let Entrance::Members(org) = &app.entrance
            && !self.github.is_active_org_member(&github_access_token, org).await?
        {
            return Err(github_account_refused(&app.entrance));
        }
        let user = self.github.find_user(&github_access_token).await?;
        if let Entrance::Owner(owner) = &app.entrance
            && !owner.eq_ignore_ascii_case(&user.login)
        {
            return Err(github_account_refused(&app.entrance));
        }
        let superadmin = self.superadmin.claim(&user.login)?;

        self.access_tokens
            .issue(&format!("{FOUNDER_DESK_PREFIX}{}", user.login), superadmin)
    }

    fn github_app(&self) -> Result<&GithubApp, HttpException> {
        self.github_app.as_ref().ok_or_else(github_sign_in_not_configured)
    }
}
