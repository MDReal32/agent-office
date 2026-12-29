use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use uuid::Uuid;

use super::add_repository::add_repository;
use super::cannot_ask::CannotAsk;
use super::commit_repository::commit_repository;
use super::connect_error::ConnectError;
use super::connection::Connection;
use super::connection_state::ConnectionState;
use super::describe_connected::describe_connected;
use super::exceptions::connection_gone::connection_gone;
use super::exceptions::connection_under_way::connection_under_way;
use super::find_repository::find_repository;
use super::found_repositories::FoundRepositories;
use super::github_repository::GithubRepository;
use super::home_reader_service::HomeReaderService;
use super::list_github_repositories::list_github_repositories;
use super::name_repository::name_repository;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::multirepo::begin_journal::begin_journal;
use crate::programs::program_runner::ProgramRunner;
use crate::work::owner::owner_note::OwnerNote;
use crate::workspace::load_office_config::load_office_config;

/// Connects a repository to an office home while the office runs. The coordinator finds it and the page asks
/// the owner whether it is the right one; only their yes there changes anything.
#[derive(Debug)]
pub struct RepositoryConnectorService {
    pub home: HomeReaderService,
    pub programs: ProgramRunner,
    pub github_host: String,
    pub events: Arc<OfficeEventBus>,
    pub asked: Mutex<Option<Connection>>,
}

impl RepositoryConnectorService {
    pub fn connection(&self) -> Option<Connection> {
        self.lock().clone()
    }

    /// Finds the repository the owner named and has the page ask about it.
    pub async fn ask(&self, words: &str) -> Result<Connection, CannotAsk> {
        let repositories = list_github_repositories(&self.programs, &self.github_host, &self.home.layout.root)
            .await
            .map_err(CannotAsk::Github)?;
        let found = match find_repository(words, repositories) {
            FoundRepositories::One(found) => *found,
            FoundRepositories::Several(names) => return Err(CannotAsk::Several(names)),
            FoundRepositories::None(similar) if similar.is_empty() => {
                return Err(CannotAsk::Unknown(words.to_owned()));
            }
            FoundRepositories::None(similar) => {
                return Err(CannotAsk::OnlySimilar {
                    wanted: words.to_owned(),
                    similar,
                });
            }
        };
        let connection = self.check(found)?;
        {
            let mut asked = self.lock();
            if asked
                .as_ref()
                .is_some_and(|asked| asked.state == ConnectionState::Connecting)
            {
                return Err(CannotAsk::Busy);
            }
            *asked = Some(connection.clone());
        }
        self.events.publish_live(OfficeEvent::ConnectionChanged);

        Ok(connection)
    }

    /// Connects the repository the owner said yes to, which goes on when their page goes away.
    pub fn accept(self: &Arc<Self>, id: &str) -> Result<Connection, HttpException> {
        let connection = {
            let mut asked = self.lock();
            let connection = asked
                .as_mut()
                .filter(|asked| asked.id == id)
                .ok_or_else(connection_gone)?;
            if connection.state == ConnectionState::Connecting {
                return Err(connection_under_way());
            }
            connection.state = ConnectionState::Connecting;
            connection.clone()
        };
        self.events.publish_live(OfficeEvent::ConnectionChanged);

        let service = self.clone();
        let accepted = connection.clone();
        tokio::spawn(async move {
            let settled = match service.connect(&accepted).await {
                Ok(()) => None,
                Err(error) => {
                    tracing::warn!(repository = accepted.github, %error, "a repository can't be connected");
                    Some(Connection {
                        state: ConnectionState::Failed {
                            problem: error.to_string(),
                        },
                        ..accepted
                    })
                }
            };
            *service.lock() = settled;
            service.events.publish_live(OfficeEvent::ConnectionChanged);
        });

        Ok(connection)
    }

    pub fn turn_down(&self, id: &str) -> Result<(), HttpException> {
        {
            let mut asked = self.lock();
            let connection = asked
                .as_ref()
                .filter(|asked| asked.id == id)
                .ok_or_else(connection_gone)?;
            if connection.state == ConnectionState::Connecting {
                return Err(connection_under_way());
            }
            *asked = None;
        }
        self.events.publish_live(OfficeEvent::ConnectionChanged);

        Ok(())
    }

    fn check(&self, found: GithubRepository) -> Result<Connection, CannotAsk> {
        let layout = &self.home.layout;
        let config = load_office_config(&layout.config_file).map_err(|error| CannotAsk::Home(error.to_string()))?;
        let is_there = config
            .repos
            .values()
            .any(|repository| repository.github.eq_ignore_ascii_case(&found.full_name));
        if is_there {
            return Err(CannotAsk::Connected(found.full_name));
        }
        if found.archived {
            return Err(CannotAsk::Archived(found.full_name));
        }
        if found.can_push == Some(false) {
            return Err(CannotAsk::ReadOnly(found.full_name));
        }

        Ok(Connection {
            id: Uuid::new_v4().to_string(),
            name: name_repository(&layout.root, &config, &self.home.work.tools.projects().configs, &found),
            github: found.full_name,
            address: found.html_url,
            description: found.description.filter(|description| !description.trim().is_empty()),
            is_private: found.private,
            branch: found.default_branch,
            pushed_at: found.pushed_at,
            state: ConnectionState::Asked,
        })
    }

    /// Everything goes back when a step fails, and nobody has gone by the new repository until all worked.
    async fn connect(&self, connection: &Connection) -> Result<(), ConnectError> {
        let root = &self.home.layout.root;
        let mut journal = begin_journal(root)?;
        let added = add_repository(&self.programs, root, &self.github_host, connection, &mut journal)
            .await
            .and_then(|()| self.home.read())
            .and_then(|view| match view.home.broken.get(&connection.name) {
                Some(problem) => Err(ConnectError::Unusable(problem.clone())),
                None => Ok(view),
            })
            .and_then(|view| {
                journal.commit()?;
                Ok(view)
            });
        let view = match added {
            Ok(view) => view,
            Err(cause) => {
                return Err(match journal.undo_all() {
                    Ok(()) => cause,
                    Err(problem) => ConnectError::NotPutBack {
                        cause: Box::new(cause),
                        problem,
                    },
                });
            }
        };

        let told = describe_connected(&view.home, &connection.name);
        if let Err(error) = commit_repository(&self.programs, root, connection).await {
            tracing::warn!(%error, "the new repository isn't committed in the office's folder");
        }
        self.home.show(view)?;
        self.home.work.tools.tell_owner(OwnerNote::reply(told));

        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Option<Connection>> {
        self.asked.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
