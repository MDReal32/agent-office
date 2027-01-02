use std::sync::{MutexGuard, PoisonError};

use rusqlite::Connection;

use super::rows::{change_row, list, read, write};
use crate::database::office_database::OfficeDatabase;
use crate::work::ideas::idea::Idea;
use crate::work::tasks::feature::Feature;

/// Keeps the ideas the office has for the owner.
#[derive(Debug, Clone)]
pub struct IdeaStoreService {
    database: OfficeDatabase,
}

impl IdeaStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    pub fn add(&self, mut idea: Idea) -> rusqlite::Result<Idea> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        transaction.execute("INSERT INTO work_ideas (body) VALUES ('')", [])?;
        idea.id = transaction.last_insert_rowid();
        write(&transaction, "work_ideas", idea.id, &idea)?;
        transaction.commit()?;

        Ok(idea)
    }

    pub fn ideas(&self) -> rusqlite::Result<Vec<Idea>> {
        list(&self.lock(), "work_ideas")
    }

    pub fn idea(&self, id: i64) -> rusqlite::Result<Option<Idea>> {
        read(&self.lock(), "work_ideas", id)
    }

    pub fn change(&self, id: i64, change: impl FnOnce(&mut Idea)) -> rusqlite::Result<Option<Idea>> {
        change_row(&self.lock(), "work_ideas", id, change)
    }

    /// The idea whose post this is.
    pub fn idea_of_post(&self, post_id: &str) -> rusqlite::Result<Option<Idea>> {
        let ideas = self.ideas()?;

        Ok(ideas.into_iter().find(|idea| idea.post_id.as_deref() == Some(post_id)))
    }

    /// Queues what an idea became, together with noting it, so that no idea is built twice.
    pub fn add_feature_of(&self, id: i64, mut feature: Feature) -> rusqlite::Result<Feature> {
        let mut connection = self.lock();
        let transaction = connection.transaction()?;
        transaction.execute("INSERT INTO work_features (body) VALUES ('')", [])?;
        feature.id = transaction.last_insert_rowid();
        write(&transaction, "work_features", feature.id, &feature)?;
        change_row(&transaction, "work_ideas", id, |idea: &mut Idea| {
            idea.feature_id = Some(feature.id);
        })?;
        transaction.commit()?;

        Ok(feature)
    }

    fn lock(&self) -> MutexGuard<'_, Connection> {
        self.database.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
