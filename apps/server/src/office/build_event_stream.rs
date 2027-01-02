use std::convert::Infallible;

use axum::response::sse::Event;
use futures_util::stream::{self, Stream, StreamExt};
use tokio::sync::broadcast::error::RecvError;

use super::founder_attendance::FounderAttendance;
use super::wait_until_closing::wait_until_closing;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_subscription::OfficeEventSubscription;

/// The office events as server-sent events, each unnamed with the event as its data: the replay
/// first, then every event as it happens, until the founder leaves or the office closes.
pub fn build_event_stream(
    subscription: OfficeEventSubscription,
    attendance: FounderAttendance,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let live = stream::unfold(
        (subscription.receiver, subscription.closing, attendance),
        |(mut receiver, mut closing, attendance)| async move {
            loop {
                let received = tokio::select! {
                    received = receiver.recv() => received,
                    () = wait_until_closing(&mut closing) => return None,
                };
                match received {
                    Ok(event) => return Some((event, (receiver, closing, attendance))),
                    Err(RecvError::Lagged(missed)) => {
                        tracing::warn!(missed, founder = %attendance.founder_desk_id, "a page fell behind the office's events");
                    }
                    Err(RecvError::Closed) => return None,
                }
            }
        },
    );

    stream::iter(subscription.replay)
        .chain(live)
        .filter_map(|event: OfficeEvent| async move {
            Event::default()
                .json_data(&event)
                .inspect_err(|error| tracing::error!(%error, "couldn't write an office event"))
                .ok()
                .map(Ok)
        })
}
