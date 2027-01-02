use std::sync::{MutexGuard, PoisonError};

use rusqlite::Connection;

use super::hire::Hire;
use crate::database::office_database::OfficeDatabase;
use crate::floor_plan::pull_request_link::PullRequestLink;

/// Keeps the hires whose pull requests are open in the database, so a restart still shows them.
#[derive(Debug, Clone)]
pub struct HireStoreService {
    database: OfficeDatabase,
}

impl HireStoreService {
    pub fn new(database: OfficeDatabase) -> Self {
        Self { database }
    }

    /// The hires in the order they were made. One that can't be read is logged and left out.
    pub fn list(&self) -> rusqlite::Result<Vec<Hire>> {
        let connection = self.lock();
        let mut statement = connection
            .prepare("SELECT agent_id, agent, room, pull_request_number, pull_request_url FROM hires ORDER BY rowid")?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    PullRequestLink {
                        number: row.get(3)?,
                        url: row.get(4)?,
                    },
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(rows
            .into_iter()
            .filter_map(|(agent_id, agent, room, pull_request)| {
                let read = serde_json::from_str(&agent).and_then(|agent| {
                    Ok(Hire {
                        agent,
                        room: room.map(|room| serde_json::from_str(&room)).transpose()?,
                        pull_request,
                    })
                });
                read.inspect_err(|error| {
                    tracing::warn!(agent_id, %error, "a hire in the database can't be read, so it is left out");
                })
                .ok()
            })
            .collect())
    }

    pub fn add(&self, hire: &Hire) -> rusqlite::Result<()> {
        let to_json = |value: &serde_json::Value| value.to_string();
        let agent = serde_json::json!(hire.agent);
        let room = hire.room.as_ref().map(|room| to_json(&serde_json::json!(room)));
        self.lock().execute(
            "INSERT OR REPLACE INTO hires (agent_id, agent, room, pull_request_number, pull_request_url) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![
                hire.agent.id,
                to_json(&agent),
                room,
                hire.pull_request.number,
                hire.pull_request.url
            ],
        )?;

        Ok(())
    }

    pub fn remove(&self, agent_id: &str) -> rusqlite::Result<()> {
        self.lock()
            .execute("DELETE FROM hires WHERE agent_id = ?1", [agent_id])?;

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

    use super::HireStoreService;
    use crate::database::migrate_database::migrate_database;
    use crate::floor_plan::pull_request_link::PullRequestLink;
    use crate::hiring::hire::Hire;
    use crate::roster::roster_agent::RosterAgent;
    use crate::roster::roster_room::RosterRoom;

    #[test]
    fn keeps_each_hire_until_it_is_removed_one_per_agent() {
        let mut connection = Connection::open_in_memory().unwrap();
        migrate_database(&mut connection).unwrap();
        let store = HireStoreService::new(Arc::new(Mutex::new(connection)));
        let hire = Hire {
            agent: RosterAgent {
                id: "researcher".to_owned(),
                description: "Reads papers.".to_owned(),
                department: Some("research".to_owned()),
                model: None,
                backup_model: None,
                effort: None,
                tools: vec!["Read".to_owned()],
                person: None,
                instructions: "You read papers.".to_owned(),
            },
            room: Some(RosterRoom {
                id: "lab".to_owned(),
                departments: vec!["research".to_owned()],
            }),
            pull_request: PullRequestLink {
                number: 7,
                url: "https://github.com/example-org/workspace/pull/7".to_owned(),
            },
        };

        store.add(&hire).unwrap();
        assert_eq!(store.list().unwrap(), vec![hire.clone()]);
        let roomless = Hire { room: None, ..hire };
        store.add(&roomless).unwrap();
        assert_eq!(store.list().unwrap(), vec![roomless]);

        store.remove("researcher").unwrap();
        assert_eq!(store.list().unwrap(), vec![]);
    }
}
