use std::sync::Arc;

use tokio::sync::watch;

use crate::auth::generate_secret::generate_secret;
use crate::auth::github_sign_ins_service::GithubSignInsService;
use crate::github::github_endpoints::GithubEndpoints;
use crate::github::github_service::GithubService;
use crate::launch::listen_address::listen_address;
use crate::launch::office_listener::OfficeListener;
use crate::setup::build_callback_url::build_callback_url;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_context::SetupContext;
use crate::setup::setup_error::SetupError;
use crate::setup::sign_in::constants::LINK_SECRET_BYTES;
use crate::setup::sign_in::owner_sign_in::OwnerSignIn;
use crate::setup::sign_in::wait_for_owner::wait_for_owner;
use crate::setup::tone::Tone;

/// Finds the owner of an office home, who alone may enter: its repositories may belong to different
/// organizations. They sign in with GitHub, so nobody has to type a username, and it is sure that
/// signing in works.
pub async fn find_office_owner(
    prompter: &mut impl Prompter,
    context: &SetupContext,
    office_url: &str,
    github: GithubEndpoints,
    (client_id, client_secret): (&str, &str),
    saved: Option<&str>,
) -> Result<String, SetupError> {
    if let Some(saved) = saved {
        let question = Question {
            title: "The office's owner",
            hint: "The only one who may enter it.",
        };
        let choices = [format!("Keep {saved}"), "Sign in as somebody else".to_owned()];
        if prompter.choose(question, &choices.each_ref().map(String::as_str), 0)? == 0 {
            return Ok(saved.to_owned());
        }
    }

    let failed = |reason: String| SetupError::SignIn { reason };
    let address = listen_address(office_url).unwrap_or_else(|| office_url.to_owned());
    let listener = OfficeListener::bind(&address)
        .await
        .map_err(|error| failed(format!("{address} can't be used, {error}")))?;
    let sign_in = Arc::new(OwnerSignIn {
        github: GithubService::with_endpoints(github).map_err(|error| failed(error.to_string()))?,
        client_id: client_id.to_owned(),
        client_secret: client_secret.to_owned(),
        callback_url: build_callback_url(office_url),
        link_secret: generate_secret(LINK_SECRET_BYTES).map_err(|error| failed(error.to_string()))?,
        started: GithubSignInsService::default(),
        owner: watch::Sender::new(None),
    });
    let link = format!("{office_url}{}", sign_in.link_path());
    let lines = [
        "Who signs in now is the office's owner, and the only one who may enter it. Your browser opens; if it doesn't, open this:".to_owned(),
        link.clone(),
    ];
    prompter.note("Sign in with GitHub", &lines)?;
    (context.open_page)(&link);
    let owner = prompter
        .wait("Waiting for you to sign in", wait_for_owner(listener, sign_in))
        .await?
        .map_err(|error| failed(error.to_string()))?
        .ok_or_else(|| failed("nobody signed in".to_owned()))?;
    prompter.say(Tone::Success, &format!("You're signed in as {owner}."))?;

    Ok(owner)
}
