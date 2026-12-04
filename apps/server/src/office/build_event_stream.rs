use std::convert::Infallible;

use axum::response::sse::Event;
use futures_util::stream::{self, Stream, StreamExt};
use tokio::sync::broadcast::error::RecvError;

use super::founder_attendance::FounderAttendance;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_subscription::OfficeEventSubscription;

/// The office events as server-sent events, each unnamed with the event as its data: the replay
/// first, then every event as it happens, for as long as the founder keeps the stream open.
pub fn build_event_stream(
    subscription: OfficeEventSubscription,
    attendance: FounderAttendance,
) -> impl Stream<Item = Result<Event, Infallible>> {
    let live = stream::unfold(
        (subscription.receiver, attendance),
        |(mut receiver, attendance)| async move {
            loop {
                match receiver.recv().await {
                    Ok(event) => return Some((event, (receiver, attendance))),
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
