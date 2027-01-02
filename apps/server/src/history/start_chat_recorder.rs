use std::sync::Arc;

use tokio::sync::broadcast::error::RecvError;
use tokio::task::JoinHandle;

use super::office_history_service::OfficeHistoryService;
use super::to_chat_record::to_chat_record;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;

/// Brings the chat back as one `chat.restored` event, then writes down every message said after it,
/// until the office stops.
pub fn start_chat_recorder(
    history: OfficeHistoryService,
    events: Arc<OfficeEventBus>,
) -> rusqlite::Result<JoinHandle<()>> {
    let messages = history.read_chat()?;
    let mut receiver = events.subscribe().receiver;
    if !messages.is_empty() {
        events.publish(OfficeEvent::ChatRestored { messages });
    }

    Ok(tokio::spawn(async move {
        loop {
            let event = match receiver.recv().await {
                Ok(event) => event,
                Err(RecvError::Lagged(missed)) => {
                    tracing::error!(missed, "the chat's history fell behind and lost messages");
                    continue;
                }
                Err(RecvError::Closed) => return,
            };
            let Some(record) = to_chat_record(&event) else {
                continue;
            };
            if let Err(error) = history.append_chat(&record) {
                tracing::error!(%error, "couldn't write a chat message down");
            }
        }
    }))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use rusqlite::Connection;

    use super::start_chat_recorder;
    use crate::database::migrate_database::migrate_database;
    use crate::events::chat_message_event::ChatMessageEvent;
    use crate::events::office_event::OfficeEvent;
    use crate::events::office_event_bus::OfficeEventBus;
    use crate::events::work_finished_status::WorkFinishedStatus;
    use crate::history::office_history_service::OfficeHistoryService;

    fn open_history() -> OfficeHistoryService {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        OfficeHistoryService::new(Arc::new(Mutex::new(connection)))
    }

    fn morning() -> ChatMessageEvent {
        ChatMessageEvent {
            actor_id: "founder".to_owned(),
            text: "Morning".to_owned(),
            conversation_id: None,
            image_ids: None,
        }
    }

    fn work_finished(actor_id: &str, summary: &str, session_id: Option<&str>) -> OfficeEvent {
        OfficeEvent::WorkFinished {
            actor_id: actor_id.to_owned(),
            task_id: "task-1".to_owned(),
            status: WorkFinishedStatus::Completed,
            summary: summary.to_owned(),
            usage: None,
            session_id: session_id.map(str::to_owned),
        }
    }

    #[tokio::test]
    async fn writes_down_chat_messages_and_reports_to_pm_and_brings_them_back_on_the_next_start() {
        let history = open_history();
        let first = Arc::new(OfficeEventBus::default());
        let recorder = start_chat_recorder(history.clone(), first.clone()).unwrap();
        first.publish(OfficeEvent::ChatMessage(morning()));
        first.publish(OfficeEvent::WorkTool {
            actor_id: "pm-coordinator".to_owned(),
            tool: "Read".to_owned(),
            detail: None,
        });
        first.publish(work_finished("ba-assistant", "The brief is clear.", None));
        first.publish(work_finished("Explore", "Found it.", Some("464ad7ab")));
        tokio::task::yield_now().await;
        recorder.abort();

        let second = Arc::new(OfficeEventBus::default());
        start_chat_recorder(history.clone(), second.clone()).unwrap();

        let report = ChatMessageEvent {
            actor_id: "ba-assistant".to_owned(),
            text: "The brief is clear.".to_owned(),
            ..morning()
        };
        assert_eq!(
            second.subscribe().replay,
            vec![OfficeEvent::ChatRestored {
                messages: vec![morning(), report]
            }]
        );
        assert_eq!(history.read_chat().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn restores_nothing_when_there_is_no_history() {
        let events = Arc::new(OfficeEventBus::default());

        start_chat_recorder(open_history(), events.clone()).unwrap();

        assert_eq!(events.subscribe().replay, vec![]);
    }
}
