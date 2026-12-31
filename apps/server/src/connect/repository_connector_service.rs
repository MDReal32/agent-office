use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;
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
use super::home_requests::HomeRequests;
use super::list_github_repositories::list_github_repositories;
use super::name_repository::name_repository;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::multirepo::begin_journal::begin_journal;
use crate::programs::program_runner::ProgramRunner;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::steps::stop_leftover_programs::stop_leftover_programs;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::load_office_config::load_office_config;

/// Connects a repository to an office home while the office runs. The coordinator finds it and the page asks
/// the owner whether it is the right one; only their yes there changes anything.
#[derive(Debug)]
pub struct RepositoryConnectorService {
    pub home: Arc<HomeReaderService>,
    pub programs: ProgramRunner,
    pub github_host: String,
    pub events: Arc<OfficeEventBus>,
    /// Shared with whoever takes repositories out, since the office changes one repository at a time.
    pub requests: Arc<Mutex<HomeRequests>>,
    /// Breaks off the connecting under way.
    pub call_off: Mutex<Option<oneshot::Sender<()>>>,
}

impl RepositoryConnectorService {
    pub fn connection(&self) -> Option<Connection> {
        self.lock().connection.clone()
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
            let mut requests = self.lock();
            requests.check_connect()?;
            requests.connection = Some(connection.clone());
        }
        self.events.publish_live(OfficeEvent::ConnectionChanged);

        Ok(connection)
    }

    /// Connects the repository the owner said yes to, which goes on when their page goes away.
    pub fn accept(self: &Arc<Self>, id: &str) -> Result<Connection, HttpException> {
        let connection = {
            let mut requests = self.lock();
            let connection = requests
                .connection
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
        let (call_off, called_off) = oneshot::channel();
        *self.call_off.lock().unwrap_or_else(PoisonError::into_inner) = Some(call_off);

        let service = self.clone();
        let accepted = connection.clone();
        tokio::spawn(async move {
            let settled = match service.connect(&accepted, called_off).await {
                Ok(()) | Err(ConnectError::CalledOff) => None,
                Err(error) => {
                    tracing::warn!(repository = accepted.github, ?error, "a repository can't be connected");
                    Some(Connection {
                        state: ConnectionState::Failed {
                            problem: error.to_string(),
                        },
                        ..accepted
                    })
                }
            };
            service.lock().connection = settled;
            service.events.publish_live(OfficeEvent::ConnectionChanged);
        });

        Ok(connection)
    }

    /// Drops the repository the owner said no to. One that is being connected is taken back first, which the
    /// page hears of.
    pub fn turn_down(&self, id: &str) -> Result<(), HttpException> {
        {
            let mut requests = self.lock();
            let connection = requests
                .connection
                .as_ref()
                .filter(|asked| asked.id == id)
                .ok_or_else(connection_gone)?;
            if connection.state == ConnectionState::Connecting {
                let call_off = self.call_off.lock().unwrap_or_else(PoisonError::into_inner).take();
                if call_off.is_some_and(|call_off| call_off.send(()).is_err()) {
                    tracing::info!("the repository was connected before it could be called off");
                }
                return Ok(());
            }
            requests.connection = None;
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
    async fn connect(&self, connection: &Connection, called_off: oneshot::Receiver<()>) -> Result<(), ConnectError> {
        let root = &self.home.layout.root;
        let mut journal = begin_journal(root)?;
        let adding = add_repository(&self.programs, root, &self.github_host, connection, &mut journal);
        let added = tokio::select! {
            added = adding => added,
            Ok(()) = called_off => Err(ConnectError::CalledOff),
        };
        let added = added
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
                stop_leftover_programs(&root.join(REPOSITORIES_DIRECTORY).join(&connection.name)).await;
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

    fn lock(&self) -> MutexGuard<'_, HomeRequests> {
        self.requests.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
