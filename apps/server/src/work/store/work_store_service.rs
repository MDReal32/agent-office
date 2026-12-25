use std::sync::{MutexGuard, PoisonError};

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::incoming_message::IncomingMessage;
use crate::database::office_database::OfficeDatabase;
use crate::work::messages::constants::KEPT_MESSAGE;
use crate::work::owner::constants::NOTE_LIMIT;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;

const FINISH_INCOMING: &str = "UPDATE work_inbox SET handled = 1, text = '' WHERE id = ?1";

/// Keeps the features, their tasks, what the office remembers between runs, and the messages to and
/// from the owner. A task or feature is changed in one go under the database's lock, so a step that
/// ends and a word of the owner's never undo each other.
#[derive(Debug, Clone)]
pub struct WorkStoreService {
    database: OfficeDatabase,
}

impl WorkStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    pub fn add_feature(&self, mut feature: Feature) -> rusqlite::Result<Feature> {
        let connection = self.lock();
        connection.execute("INSERT INTO work_features (body) VALUES ('')", [])?;
        feature.id = connection.last_insert_rowid();
        write(&connection, "work_features", feature.id, &feature)?;

        Ok(feature)
    }

    /// Adds a feature the owner asked for in a message, and puts the message away with it, so none is
    /// lost or taken twice.
    pub fn add_feature_from(&self, message_id: i64, mut feature: Feature) -> rusqlite::Result<Feature> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        transaction.execute("INSERT INTO work_features (body) VALUES ('')", [])?;
        feature.id = transaction.last_insert_rowid();
        write(&transaction, "work_features", feature.id, &feature)?;
        transaction.execute(FINISH_INCOMING, [message_id])?;
        transaction.commit()?;

        Ok(feature)
    }

    pub fn features(&self) -> rusqlite::Result<Vec<Feature>> {
        list(&self.lock(), "work_features")
    }

    pub fn feature(&self, id: i64) -> rusqlite::Result<Option<Feature>> {
        read(&self.lock(), "work_features", id)
    }

    pub fn change_feature(&self, id: i64, change: impl FnOnce(&mut Feature)) -> rusqlite::Result<Option<Feature>> {
        change_row(&self.lock(), "work_features", id, change)
    }

    pub fn add_task(&self, mut task: WorkTask) -> rusqlite::Result<WorkTask> {
        let connection = self.lock();
        connection.execute("INSERT INTO work_tasks (body) VALUES ('')", [])?;
        task.id = connection.last_insert_rowid();
        write(&connection, "work_tasks", task.id, &task)?;

        Ok(task)
    }

    /// Adds tasks that come from another one, such as a plan's, and changes that one and its feature with
    /// them, all or nothing. A new task's `depends_on` counts the new ones from 1 and is turned into
    /// their ids. Answers whether the other task was still wanted.
    pub fn add_tasks_from(
        &self,
        task_id: i64,
        tasks: Vec<WorkTask>,
        change_task: impl FnOnce(&mut WorkTask, &[i64]),
        change_feature: impl FnOnce(&mut Feature),
    ) -> rusqlite::Result<bool> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let Some(mut source) =
            read::<WorkTask>(&transaction, "work_tasks", task_id)?.filter(|task| task.state != TaskState::Cancelled)
        else {
            return Ok(false);
        };
        let mut ids: Vec<i64> = Vec::new();
        for mut task in tasks {
            transaction.execute("INSERT INTO work_tasks (body) VALUES ('')", [])?;
            task.id = transaction.last_insert_rowid();
            task.depends_on = task
                .depends_on
                .iter()
                .filter_map(|&number| ids.get(usize::try_from(number).ok()?.checked_sub(1)?).copied())
                .collect();
            write(&transaction, "work_tasks", task.id, &task)?;
            ids.push(task.id);
        }
        change_task(&mut source, &ids);
        write(&transaction, "work_tasks", task_id, &source)?;
        change_row(&transaction, "work_features", source.feature_id, change_feature)?;
        transaction.commit()?;

        Ok(true)
    }

    pub fn tasks(&self) -> rusqlite::Result<Vec<WorkTask>> {
        list(&self.lock(), "work_tasks")
    }

    pub fn task(&self, id: i64) -> rusqlite::Result<Option<WorkTask>> {
        read(&self.lock(), "work_tasks", id)
    }

    pub fn change_task(&self, id: i64, change: impl FnOnce(&mut WorkTask)) -> rusqlite::Result<Option<WorkTask>> {
        change_row(&self.lock(), "work_tasks", id, change)
    }

    pub fn value<T: DeserializeOwned>(&self, name: &str) -> rusqlite::Result<Option<T>> {
        let body: Option<String> = self
            .lock()
            .query_row("SELECT value FROM work_values WHERE name = ?1", [name], |row| {
                row.get(0)
            })
            .optional()?;

        body.map(|body| parse(&body)).transpose()
    }

    pub fn set_value(&self, name: &str, value: &impl Serialize) -> rusqlite::Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO work_values (name, value) VALUES (?1, ?2)",
            params![name, to_json(value)?],
        )?;

        Ok(())
    }

    /// Keeps a note for the owner, in the place of an older one about the same thing.
    pub fn add_note(&self, mut note: OwnerNote) -> rusqlite::Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        let kept: Vec<OwnerNote> = list(&transaction, "work_notes")?;
        let too_many = (kept.len() + 1).saturating_sub(NOTE_LIMIT);
        let is_replaced = |old: &OwnerNote| old.topic.is_some() && old.topic == note.topic;
        for (index, old) in kept.iter().enumerate() {
            if index < too_many || is_replaced(old) {
                transaction.execute("DELETE FROM work_notes WHERE id = ?1", [old.id])?;
            }
        }
        transaction.execute("INSERT INTO work_notes (body) VALUES ('')", [])?;
        note.id = transaction.last_insert_rowid();
        write(&transaction, "work_notes", note.id, &note)?;

        transaction.commit()
    }

    pub fn notes(&self) -> rusqlite::Result<Vec<OwnerNote>> {
        list(&self.lock(), "work_notes")
    }

    pub fn remove_notes(&self, ids: &[i64]) -> rusqlite::Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        for id in ids {
            transaction.execute("DELETE FROM work_notes WHERE id = ?1", [id])?;
        }

        transaction.commit()
    }

    /// Notes that the office's chat shows these, so only Discord still has to.
    pub fn mark_in_chat(&self, ids: &[i64]) -> rusqlite::Result<()> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        for id in ids {
            change_row(&transaction, "work_notes", *id, |note: &mut OwnerNote| {
                note.in_chat = true
            })?;
        }

        transaction.commit()
    }

    /// Takes back what the owner wasn't told yet about something that no longer matters.
    pub fn forget_note(&self, topic: &str) -> rusqlite::Result<()> {
        let mut notes = self.notes()?;
        notes.retain(|note| note.topic.as_deref() == Some(topic));
        let ids: Vec<i64> = notes.iter().map(|note| note.id).collect();

        self.remove_notes(&ids)
    }

    /// Keeps a message for later, and answers whether it is new: the same may be handed over
    /// twice after a break in the connection.
    pub fn add_incoming(&self, source_id: &str, text: &str, image_ids: &[String]) -> rusqlite::Result<bool> {
        let added = self.lock().execute(
            "INSERT OR IGNORE INTO work_inbox (source_id, text, image_ids) VALUES (?1, ?2, ?3)",
            params![source_id, text, to_json(&image_ids)?],
        )?;

        Ok(added > 0)
    }

    pub fn incoming(&self) -> rusqlite::Result<Vec<IncomingMessage>> {
        self.lock()
            .prepare("SELECT id, source_id, text, image_ids FROM work_inbox WHERE handled = 0 ORDER BY id")?
            .query_map([], |row| {
                Ok(IncomingMessage {
                    id: row.get(0)?,
                    source_id: row.get(1)?,
                    text: row.get(2)?,
                    image_ids: parse(&row.get::<_, String>(3)?)?,
                })
            })?
            .collect()
    }

    /// Whether a message waits for its answer, not counting those the owner heard are kept for later.
    pub fn has_unanswered(&self) -> rusqlite::Result<bool> {
        let last_kept: i64 = self.value(KEPT_MESSAGE)?.unwrap_or_default();

        Ok(self.incoming()?.iter().any(|message| message.id > last_kept))
    }

    pub fn finish_incoming(&self, id: i64) -> rusqlite::Result<()> {
        self.lock().execute(FINISH_INCOMING, [id])?;

        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn list<T: DeserializeOwned>(connection: &Connection, table: &str) -> rusqlite::Result<Vec<T>> {
    let bodies = connection
        .prepare(&format!("SELECT body FROM {table} ORDER BY id"))?
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    bodies.iter().map(|body| parse(body)).collect()
}

fn read<T: DeserializeOwned>(connection: &Connection, table: &str, id: i64) -> rusqlite::Result<Option<T>> {
    let body: Option<String> = connection
        .query_row(&format!("SELECT body FROM {table} WHERE id = ?1"), [id], |row| {
            row.get(0)
        })
        .optional()?;

    body.map(|body| parse(&body)).transpose()
}

fn change_row<T: DeserializeOwned + Serialize>(
    connection: &Connection,
    table: &str,
    id: i64,
    change: impl FnOnce(&mut T),
) -> rusqlite::Result<Option<T>> {
    let Some(mut row) = read(connection, table, id)? else {
        return Ok(None);
    };
    change(&mut row);
    write(connection, table, id, &row)?;

    Ok(Some(row))
}

fn write(connection: &Connection, table: &str, id: i64, row: &impl Serialize) -> rusqlite::Result<()> {
    connection.execute(
        &format!("UPDATE {table} SET body = ?1 WHERE id = ?2"),
        params![to_json(row)?, id],
    )?;

    Ok(())
}

fn parse<T: DeserializeOwned>(body: &str) -> rusqlite::Result<T> {
    serde_json::from_str(body)
        .map_err(|error| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(error)))
}

fn to_json(value: &impl Serialize) -> rusqlite::Result<String> {
    serde_json::to_string(value).map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use rusqlite::Connection;

    use super::WorkStoreService;
    use crate::database::migrate_database::migrate_database;
    use crate::work::owner::owner_note::OwnerNote;
    use crate::work::tasks::feature::Feature;
    use crate::work::tasks::task_kind::TaskKind;
    use crate::work::tasks::task_state::TaskState;
    use crate::work::tasks::work_task::WorkTask;

    fn store() -> WorkStoreService {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        WorkStoreService::new(Arc::new(Mutex::new(connection)))
    }

    #[test]
    fn keeps_features_and_tasks_and_changes_them_in_place() {
        let store = store();
        let feature = store.add_feature(Feature::new("shop", "add a wish list")).unwrap();
        let task = store
            .add_task(WorkTask::new(feature.id, "shop", TaskKind::Plan, "Plan it"))
            .unwrap();

        store
            .change_task(task.id, |task| task.state = TaskState::Running)
            .unwrap();

        assert_eq!(store.features().unwrap(), vec![feature]);
        assert_eq!(store.task(task.id).unwrap().unwrap().state, TaskState::Running);
        assert_eq!(store.change_task(99, |_| {}).unwrap(), None);
    }

    #[test]
    fn adds_a_plans_tasks_with_their_order_unless_it_was_cancelled() {
        let store = store();
        let feature = store.add_feature(Feature::new("shop", "add a wish list")).unwrap();
        let plan = store
            .add_task(WorkTask::new(feature.id, "shop", TaskKind::Plan, "Plan it"))
            .unwrap();
        let tasks = || {
            let build = WorkTask::new(feature.id, "shop", TaskKind::Build, "Build it");
            let second = WorkTask {
                depends_on: vec![1],
                ..build.clone()
            };
            vec![build, second]
        };
        let add = || {
            store
                .add_tasks_from(plan.id, tasks(), |plan, _| plan.state = TaskState::Done, |_| {})
                .unwrap()
        };

        assert!(add());
        let added = store.tasks().unwrap();
        assert_eq!(added[0].state, TaskState::Done);
        assert_eq!(added[2].depends_on, [added[1].id]);

        store
            .change_task(plan.id, |plan| plan.state = TaskState::Cancelled)
            .unwrap();
        assert!(!add());
        assert_eq!(store.tasks().unwrap().len(), 3);
    }

    #[test]
    fn keeps_only_the_newest_note_about_a_thing() {
        let store = store();
        store.add_note(OwnerNote::news("limits", "Paused.")).unwrap();
        store.add_note(OwnerNote::reply("One.")).unwrap();
        store.add_note(OwnerNote::reply("Two.")).unwrap();
        store.add_note(OwnerNote::news("limits", "Paused again.")).unwrap();
        let texts = || -> Vec<String> { store.notes().unwrap().into_iter().map(|note| note.text).collect() };

        assert_eq!(texts(), ["One.", "Two.", "Paused again."]);

        store.forget_note("limits").unwrap();
        assert_eq!(texts(), ["One.", "Two."]);
    }

    #[test]
    fn takes_a_message_from_the_owner_once() {
        let store = store();

        assert!(store.add_incoming("discord-1", "status", &[]).unwrap());
        let message = store.incoming().unwrap().remove(0);
        store.finish_incoming(message.id).unwrap();

        assert!(!store.add_incoming("discord-1", "status", &[]).unwrap());
        assert!(store.incoming().unwrap().is_empty());
    }

    #[test]
    fn remembers_values_by_name() {
        let store = store();
        assert_eq!(store.value::<bool>("paused").unwrap(), None);

        store.set_value("paused", &true).unwrap();

        assert_eq!(store.value::<bool>("paused").unwrap(), Some(true));
    }
}
