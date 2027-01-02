use tokio::sync::watch;

use super::constants::SIGN_IN_PATH;

use crate::auth::build_code_challenge::build_code_challenge;
use crate::auth::github_sign_ins_service::GithubSignInsService;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::github::github_authorize_request::GithubAuthorizeRequest;
use crate::github::github_code_exchange::GithubCodeExchange;
use crate::github::github_service::GithubService;

/// The one sign-in setup waits for. Only who has the link from the terminal can start it, so nobody
/// else in the network becomes the owner by being faster.
pub struct OwnerSignIn {
    pub github: GithubService,
    pub client_id: String,
    pub client_secret: String,
    pub callback_url: String,
    pub link_secret: String,
    pub started: GithubSignInsService,
    pub owner: watch::Sender<Option<String>>,
}

impl OwnerSignIn {
    /// The path of the link, which works as often as it is opened.
    pub fn link_path(&self) -> String {
        format!("{SIGN_IN_PATH}/{}", self.link_secret)
    }

    /// GitHub's page for a new sign-in.
    pub fn start(&self) -> Result<String, HttpException> {
        let (state, code_verifier) = self.started.open(&self.callback_url).map_err(internal_server_error)?;

        self.github.build_authorize_url(&GithubAuthorizeRequest {
            client_id: &self.client_id,
            redirect_uri: &self.callback_url,
            state: &state,
            code_challenge: &build_code_challenge(&code_verifier),
        })
    }

    /// Who signed in, or None when `state` isn't of a sign-in started here or GitHub refuses the code.
    pub async fn finish(&self, state: &str, code: &str) -> Result<Option<String>, HttpException> {
        let Some(started) = self.started.consume(state) else {
            return Ok(None);
        };
        let access_token = self
            .github
            .exchange_code(&GithubCodeExchange {
                client_id: &self.client_id,
                client_secret: &self.client_secret,
                code,
                redirect_uri: &started.callback_url,
                code_verifier: &started.code_verifier,
            })
            .await?;
        let Some(access_token) = access_token else {
            return Ok(None);
        };
        let user = self.github.find_user(&access_token).await?;

        Ok(Some(user.login))
    }
}
