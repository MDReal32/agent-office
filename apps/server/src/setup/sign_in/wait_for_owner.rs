use std::sync::Arc;

use axum::Router;
use axum::routing::get;

use super::constants::SIGN_IN_PATH;
use super::finish_owner_sign_in::finish_owner_sign_in;
use super::owner_sign_in::OwnerSignIn;
use super::start_owner_sign_in::start_owner_sign_in;
use crate::events::office_event_bus::OfficeEventBus;
use crate::github::constants::GITHUB_CALLBACK_PATH;
use crate::launch::office_listener::OfficeListener;
use crate::launch::serve_office::serve_office;

/// Serves the sign-in where the office will run, until somebody signed in, and answers their login.
pub async fn wait_for_owner(listener: OfficeListener, sign_in: Arc<OwnerSignIn>) -> std::io::Result<Option<String>> {
    let mut owner = sign_in.owner.subscribe();
    let known = sign_in.owner.subscribe();
    let router = Router::new()
        .route(&format!("{SIGN_IN_PATH}/{{secret}}"), get(start_owner_sign_in))
        .route(GITHUB_CALLBACK_PATH, get(finish_owner_sign_in))
        .with_state(sign_in);
    serve_office(listener, router, Arc::new(OfficeEventBus::default()), async move {
        owner.wait_for(Option::is_some).await.ok();
    })
    .await?;

    Ok(known.borrow().clone())
}
