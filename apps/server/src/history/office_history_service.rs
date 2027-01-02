use std::sync::{MutexGuard, PoisonError};

use rusqlite::{Connection, OptionalExtension};

use super::trim_chat::trim_chat;
use crate::database::office_database::OfficeDatabase;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::floor_plan::constants::SESSION_DESK_PREFIX;

/// Keeps in the database what a restart would otherwise lose: the chat, and the ids of PM's Claude
/// Code session and of each agent's the founder wrote to directly, so they are resumed.
#[derive(Debug, Clone)]
pub struct OfficeHistoryService {
    database: OfficeDatabase,
}

impl OfficeHistoryService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    /// The chat as it was kept, the oldest message first. A row whose images can't be read is logged
    /// and left out.
    pub fn read_chat(&self) -> rusqlite::Result<Vec<ChatMessageEvent>> {
        let connection = self.lock();
        trim_chat(&connection, false)?;
        trim_chat(&connection, true)?;
        let mut statement = connection
            .prepare("SELECT id, actor_id, text, conversation_id, image_ids FROM chat_messages ORDER BY id")?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(rows
            .into_iter()
            .filter_map(|(id, actor_id, text, conversation_id, image_ids)| {
                let image_ids = match image_ids
                    .map(|json| serde_json::from_str::<Vec<String>>(&json))
                    .transpose()
                {
                    Ok(image_ids) => image_ids,
                    Err(error) => {
                        tracing::warn!(id, %error, "a chat message in the database can't be read, so it is left out");
                        return None;
                    }
                };
                Some(ChatMessageEvent {
                    actor_id,
                    text,
                    conversation_id,
                    image_ids,
                })
            })
            .collect())
    }

    /// Writes the message down, in place of the oldest one once its kind of conversation holds as many
    /// as are kept.
    pub fn append_chat(&self, message: &ChatMessageEvent) -> rusqlite::Result<()> {
        let image_ids = message
            .image_ids
            .as_ref()
            .map(|image_ids| serde_json::Value::from(image_ids.clone()).to_string());
        let of_session = message
            .conversation_id
            .as_ref()
            .is_some_and(|conversation_id| conversation_id.starts_with(SESSION_DESK_PREFIX));
        let connection = self.lock();
        connection.execute(
            "INSERT INTO chat_messages (actor_id, text, conversation_id, image_ids) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![message.actor_id, message.text, message.conversation_id, image_ids],
        )?;

        trim_chat(&connection, of_session)
    }

    pub fn read_pm_session_id(&self) -> rusqlite::Result<Option<String>> {
        self.lock()
            .query_row("SELECT session_id FROM pm_session WHERE id = 1", [], |row| row.get(0))
            .optional()
    }

    pub fn write_pm_session_id(&self, session_id: &str) -> rusqlite::Result<()> {
        self.lock().execute(
            "INSERT INTO pm_session (id, session_id) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET session_id = excluded.session_id",
            [session_id],
        )?;

        Ok(())
    }

    pub fn read_agent_session_id(&self, agent_id: &str) -> rusqlite::Result<Option<String>> {
        self.lock()
            .query_row(
                "SELECT session_id FROM agent_sessions WHERE agent_id = ?1",
                [agent_id],
                |row| row.get(0),
            )
            .optional()
    }

    pub fn write_agent_session_id(&self, agent_id: &str, session_id: &str) -> rusqlite::Result<()> {
        self.lock().execute(
            "INSERT INTO agent_sessions (agent_id, session_id) VALUES (?1, ?2) ON CONFLICT (agent_id) DO UPDATE SET session_id = excluded.session_id",
            [agent_id, session_id],
        )?;

        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use rusqlite::Connection;

    use super::OfficeHistoryService;
    use crate::database::migrate_database::migrate_database;
    use crate::database::office_database::OfficeDatabase;
    use crate::events::chat_message_event::ChatMessageEvent;
    use crate::history::constants::{CHAT_HISTORY_LIMIT, SESSION_CHAT_HISTORY_LIMIT};

    fn open_test_database() -> OfficeDatabase {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        Arc::new(Mutex::new(connection))
    }

    fn message(text: &str) -> ChatMessageEvent {
        ChatMessageEvent {
            actor_id: "founder".to_owned(),
            text: text.to_owned(),
            conversation_id: None,
            image_ids: None,
        }
    }

    #[test]
    fn reads_back_the_chat_it_wrote_in_order_with_its_images() {
        let history = OfficeHistoryService::new(open_test_database());
        assert_eq!(history.read_chat().unwrap(), vec![]);
        let done = ChatMessageEvent {
            actor_id: "session-464ad7ab".to_owned(),
            conversation_id: Some("session-464ad7ab".to_owned()),
            image_ids: Some(vec!["a.png".to_owned()]),
            ..message("Done")
        };

        history.append_chat(&message("Morning")).unwrap();
        history.append_chat(&done).unwrap();

        assert_eq!(history.read_chat().unwrap(), vec![message("Morning"), done]);
    }

    #[test]
    fn keeps_only_the_last_messages_deleting_the_older_ones() {
        let database = open_test_database();
        let history = OfficeHistoryService::new(database.clone());
        for index in 0..=CHAT_HISTORY_LIMIT {
            history.append_chat(&message(&format!("message {index}"))).unwrap();
        }

        let chat = history.read_chat().unwrap();

        assert_eq!(chat.len(), usize::try_from(CHAT_HISTORY_LIMIT).unwrap());
        assert_eq!(chat[0].text, "message 1");
        let count: i64 = database
            .lock()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM chat_messages", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, CHAT_HISTORY_LIMIT);
    }

    #[test]
    fn keeps_the_office_own_chat_however_much_the_sessions_outside_it_say() {
        let history = OfficeHistoryService::new(open_test_database());
        let said_outside = |text: String| ChatMessageEvent {
            actor_id: "session-464ad7ab".to_owned(),
            conversation_id: Some("session-464ad7ab".to_owned()),
            ..message(&text)
        };
        let to_hr = ChatMessageEvent {
            conversation_id: Some("hr".to_owned()),
            ..message("Hire a tester")
        };
        history.append_chat(&message("Morning")).unwrap();
        history.append_chat(&to_hr).unwrap();
        for index in 0..=CHAT_HISTORY_LIMIT {
            history.append_chat(&said_outside(format!("message {index}"))).unwrap();
        }

        let chat = history.read_chat().unwrap();

        let kept = usize::try_from(SESSION_CHAT_HISTORY_LIMIT).unwrap();
        assert_eq!(chat.len(), 2 + kept);
        assert_eq!(chat[..2], [message("Morning"), to_hr]);
        assert_eq!(
            chat.last(),
            Some(&said_outside(format!("message {CHAT_HISTORY_LIMIT}")))
        );
    }

    #[test]
    fn keeps_pm_session_id_and_each_agent_replacing_them_when_they_change() {
        let history = OfficeHistoryService::new(open_test_database());
        assert_eq!(history.read_pm_session_id().unwrap(), None);
        assert_eq!(history.read_agent_session_id("hr").unwrap(), None);

        history.write_pm_session_id("pm-1").unwrap();
        history.write_pm_session_id("pm-2").unwrap();
        history.write_agent_session_id("hr", "hr-1").unwrap();

        assert_eq!(history.read_pm_session_id().unwrap().as_deref(), Some("pm-2"));
        assert_eq!(history.read_agent_session_id("hr").unwrap().as_deref(), Some("hr-1"));
    }
}
