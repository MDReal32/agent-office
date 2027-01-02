use std::sync::Arc;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;

use super::answer_plain_messages::answer_plain_messages;
use super::answer_slow_messages::answer_slow_messages;
use super::ask_coordinator::ask_coordinator;
use super::tell_later_answers::tell_later_answers;
use super::wait_for_messages::wait_for_messages;
use crate::session::office_session_service::OfficeSessionService;
use crate::work::chat::post_notes::post_notes;
use crate::work::flow::step_error::StepError;
use crate::work::service::work_service::WorkService;

/// Answers the owner for as long as the office runs, each time they stopped writing. Each kind of
/// message has a loop of its own, so none is obeyed late because of a model or the network.
pub async fn attend_messages(work: Arc<WorkService>, pm: Arc<OfficeSessionService>) {
    tokio::join!(
        keep_answering(&work, || answer_plain_messages(&work).boxed()),
        keep_answering(&work, || answer_slow_messages(&work).boxed()),
        keep_answering(&work, || ask_coordinator(&work, &pm).boxed()),
        tell_later_answers(&work.tools, &pm.turns),
        post_notes(&work.tools),
    );
}

async fn keep_answering<'a>(work: &'a WorkService, answer: impl Fn() -> BoxFuture<'a, Result<(), StepError>>) {
    let mut inbox = work.inbox.subscribe();
    loop {
        wait_for_messages(work, &mut inbox).await;
        if let Err(error) = answer().await {
            tracing::error!(%error, "the owner's messages can't be answered");
        }
        work.tools.noted.notify_one();
    }
}
