use std::sync::Arc;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Response;

use super::github_answer::GithubAnswer;
use super::owner_sign_in::OwnerSignIn;
use super::show_sign_in_page::show_sign_in_page;
use crate::github::is_github_login::is_github_login;

const NOT_SIGNED_IN: &str = "You're not signed in";

/// Takes the browser back from GitHub, and tells setup who signed in.
pub async fn finish_owner_sign_in(
    State(sign_in): State<Arc<OwnerSignIn>>,
    Query(answer): Query<GithubAnswer>,
) -> Response {
    let (Some(state), Some(code)) = (&answer.state, &answer.code) else {
        return show_sign_in_page(
            StatusCode::BAD_REQUEST,
            NOT_SIGNED_IN,
            "GitHub didn't let you through. Open the link in the terminal again to try once more.",
        );
    };
    let login = match sign_in.finish(state, code).await {
        Ok(login) => login.filter(|login| is_github_login(login)),
        Err(problem) => {
            return show_sign_in_page(
                problem.status,
                NOT_SIGNED_IN,
                "GitHub couldn't be asked who you are. Open the link in the terminal again to try once more.",
            );
        }
    };
    let Some(login) = login else {
        return show_sign_in_page(
            StatusCode::UNAUTHORIZED,
            NOT_SIGNED_IN,
            "This sign-in is no longer valid. Open the link in the terminal again to try once more.",
        );
    };
    let page = show_sign_in_page(
        StatusCode::OK,
        &format!("Hi, {login}!"),
        "You're the office's owner. Go back to the terminal to finish setup.",
    );
    sign_in.owner.send_replace(Some(login));

    page
}
