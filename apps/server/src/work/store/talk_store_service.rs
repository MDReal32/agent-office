use std::sync::{MutexGuard, PoisonError};

use rusqlite::{Connection, params};

use super::rows::{change_row, list, parse, read, to_json, write};
use crate::database::office_database::OfficeDatabase;
use crate::work::talk::question::Question;
use crate::work::talk::talk_message::TalkMessage;

/// Keeps what the agents say in the features' threads, and the questions they ask there.
#[derive(Debug, Clone)]
pub struct TalkStoreService {
    database: OfficeDatabase,
}

impl TalkStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    /// Keeps a message, and what it does to the question it belongs to.
    pub fn add_message(
        &self,
        message: TalkMessage,
        change_question: impl FnOnce(&mut Question),
    ) -> rusqlite::Result<TalkMessage> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let mut message = message;
        if let Some(question_id) = message.question_id {
            let question = change_row(&transaction, "work_questions", question_id, change_question)?;
            message.is_due &= question.is_some_and(|question| message.to != Some(question.asker));
        }
        let message = insert_message(&transaction, message)?;
        transaction.commit()?;

        Ok(message)
    }

    /// Keeps a question together with the message that asks it.
    pub fn add_question(&self, mut question: Question, message: TalkMessage) -> rusqlite::Result<Question> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        transaction.execute("INSERT INTO work_questions (body) VALUES ('')", [])?;
        question.id = transaction.last_insert_rowid();
        write(&transaction, "work_questions", question.id, &question)?;
        insert_message(
            &transaction,
            TalkMessage {
                question_id: Some(question.id),
                ..message
            },
        )?;
        transaction.commit()?;

        Ok(question)
    }

    pub fn questions(&self) -> rusqlite::Result<Vec<Question>> {
        list(&self.lock(), "work_questions")
    }

    pub fn question(&self, id: i64) -> rusqlite::Result<Option<Question>> {
        read(&self.lock(), "work_questions", id)
    }

    pub fn change_question(&self, id: i64, change: impl FnOnce(&mut Question)) -> rusqlite::Result<Option<Question>> {
        change_row(&self.lock(), "work_questions", id, change)
    }

    /// A feature's thread, oldest first.
    pub fn messages(&self, feature_id: i64) -> rusqlite::Result<Vec<TalkMessage>> {
        self.select("feature_id = ?1", feature_id)
    }

    /// What was said after the message with this id, in any thread.
    pub fn messages_after(&self, id: i64) -> rusqlite::Result<Vec<TalkMessage>> {
        self.select("id > ?1", id)
    }

    /// Everything somebody still has to have a turn for.
    pub fn due_messages(&self) -> rusqlite::Result<Vec<TalkMessage>> {
        self.select("is_due = ?1", 1)
    }

    pub fn change_message(&self, id: i64, change: impl FnOnce(&mut TalkMessage)) -> rusqlite::Result<()> {
        let connection = self.lock();
        if let Some(message) = change_row(&connection, "work_talk", id, change)? {
            connection.execute(
                "UPDATE work_talk SET is_due = ?1 WHERE id = ?2",
                params![message.is_due, id],
            )?;
        }

        Ok(())
    }

    /// Nobody has to say anything more to a question that is closed.
    pub fn finish_turns(&self, question_id: i64) -> rusqlite::Result<()> {
        for message in self.due_messages()? {
            if message.question_id == Some(question_id) {
                self.change_message(message.id, |message| message.is_due = false)?;
            }
        }

        Ok(())
    }

    fn select(&self, condition: &str, value: i64) -> rusqlite::Result<Vec<TalkMessage>> {
        let connection = self.lock();
        let bodies = connection
            .prepare(&format!("SELECT body FROM work_talk WHERE {condition} ORDER BY id"))?
            .query_map([value], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        bodies.iter().map(|body| parse(body)).collect()
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn insert_message(connection: &Connection, mut message: TalkMessage) -> rusqlite::Result<TalkMessage> {
    connection.execute(
        "INSERT INTO work_talk (feature_id, is_due, body) VALUES (?1, ?2, '')",
        params![message.feature_id, message.is_due],
    )?;
    message.id = connection.last_insert_rowid();
    connection.execute(
        "UPDATE work_talk SET body = ?1 WHERE id = ?2",
        params![to_json(&message)?, message.id],
    )?;

    Ok(message)
}
