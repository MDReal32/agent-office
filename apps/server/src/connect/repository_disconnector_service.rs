use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::oneshot;
use uuid::Uuid;

use super::cannot_ask::CannotAsk;
use super::commit_removed_repository::commit_removed_repository;
use super::constants::LOOK_AT_AGENTS_EVERY;
use super::describe_disconnected::describe_disconnected;
use super::disconnect_error::DisconnectError;
use super::disconnection::Disconnection;
use super::disconnection_state::DisconnectionState;
use super::exceptions::disconnection_gone::disconnection_gone;
use super::exceptions::disconnection_under_way::disconnection_under_way;
use super::find_kept_folder::find_kept_folder;
use super::home_reader_service::HomeReaderService;
use super::home_requests::HomeRequests;
use super::remove_repository::remove_repository;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::multirepo::begin_journal::begin_journal;
use crate::programs::program_runner::ProgramRunner;
use crate::session::constants::ANSWER_PATIENCE;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::steps::stop_leftover_programs::stop_leftover_programs;
use crate::workspace::constants::REPOSITORIES_DIRECTORY;
use crate::workspace::load_office_config::load_office_config;

/// Takes a repository out of an office home while the office runs. The coordinator names it and the page
/// asks the owner whether it really leaves; only their yes there changes anything, and nothing is deleted.
#[derive(Debug)]
pub struct RepositoryDisconnectorService {
    pub home: Arc<HomeReaderService>,
    pub programs: ProgramRunner,
    pub github_host: String,
    pub events: Arc<OfficeEventBus>,
    /// Shared with whoever connects repositories, since the office changes one repository at a time.
    pub requests: Arc<Mutex<HomeRequests>>,
    /// Breaks off the waiting for the repository's agents and for the coordinator's answer.
    pub call_off: Mutex<Option<oneshot::Sender<()>>>,
    pub turns: Arc<CoordinatorTurns>,
}

impl RepositoryDisconnectorService {
    pub fn disconnection(&self) -> Option<Disconnection> {
        self.lock().disconnection.clone()
    }

    /// Has the page ask whether the repository the owner named really leaves.
    pub fn ask(&self, name: &str) -> Result<Disconnection, CannotAsk> {
        let disconnection = self.check(name)?;
        {
            let mut requests = self.lock();
            requests.check_disconnect()?;
            requests.disconnection = Some(disconnection.clone());
        }
        self.events.publish_live(OfficeEvent::DisconnectionChanged);

        Ok(disconnection)
    }

    /// Takes out the repository the owner said yes to, once its agents have saved their work. It goes on when
    /// their page goes away.
    pub fn accept(self: &Arc<Self>, id: &str) -> Result<Disconnection, HttpException> {
        let (call_off, called_off) = oneshot::channel();
        let disconnection = {
            let mut requests = self.lock();
            let disconnection = requests
                .disconnection
                .as_mut()
                .filter(|asked| asked.id == id)
                .ok_or_else(disconnection_gone)?;
            if disconnection.state.is_under_way() {
                return Err(disconnection_under_way());
            }
            disconnection.state = DisconnectionState::Stopping;
            *self.call_off.lock().unwrap_or_else(PoisonError::into_inner) = Some(call_off);
            disconnection.clone()
        };
        self.events.publish_live(OfficeEvent::DisconnectionChanged);

        let service = self.clone();
        let name = disconnection.name.clone();
        tokio::spawn(async move {
            let failed = match service.disconnect(&name, called_off).await {
                Ok(()) | Err(DisconnectError::CalledOff) => None,
                Err(error) => {
                    tracing::warn!(repository = name, ?error, "a repository can't be taken out");
                    Some(DisconnectionState::Failed {
                        problem: error.to_string(),
                    })
                }
            };
            {
                let mut requests = service.lock();
                requests.disconnection = requests
                    .disconnection
                    .take()
                    .zip(failed)
                    .map(|(disconnection, state)| Disconnection { state, ..disconnection });
            }
            service.events.publish_live(OfficeEvent::DisconnectionChanged);
        });

        Ok(disconnection)
    }

    /// Drops the request the owner said no to. While the repository's agents still save or the coordinator
    /// still answers, it is called off instead, which the page hears of. Once the repository is being taken
    /// out it is too late.
    pub fn turn_down(&self, id: &str) -> Result<(), HttpException> {
        {
            let mut requests = self.lock();
            let disconnection = requests
                .disconnection
                .as_ref()
                .filter(|asked| asked.id == id)
                .ok_or_else(disconnection_gone)?;
            if disconnection.state == DisconnectionState::Disconnecting {
                return Err(disconnection_under_way());
            }
            if disconnection.state == DisconnectionState::Stopping {
                let call_off = self.call_off.lock().unwrap_or_else(PoisonError::into_inner).take();
                if call_off.is_some_and(|call_off| call_off.send(()).is_err()) {
                    tracing::info!("the repository's agents had stopped before it could be called off");
                }
                return Ok(());
            }
            requests.disconnection = None;
        }
        self.events.publish_live(OfficeEvent::DisconnectionChanged);

        Ok(())
    }

    fn check(&self, wanted: &str) -> Result<Disconnection, CannotAsk> {
        let layout = &self.home.layout;
        if !layout.is_home() {
            return Err(CannotAsk::NotHome);
        }
        let main = layout
            .main_repository()
            .and_then(|main| main.strip_prefix(layout.root.join(REPOSITORIES_DIRECTORY)).ok())
            .and_then(|main| main.to_str())
            .filter(|main| main.eq_ignore_ascii_case(wanted));
        if let Some(main) = main {
            return Err(CannotAsk::Main(main.to_owned()));
        }
        let config = load_office_config(&layout.config_file).map_err(|error| CannotAsk::Home(error.to_string()))?;
        let connected = config.repos.iter().find(|(name, _)| name.eq_ignore_ascii_case(wanted));
        let Some((name, repository)) = connected else {
            return Err(CannotAsk::NotConnected {
                name: wanted.to_owned(),
                connected: config.repos.keys().cloned().collect(),
            });
        };

        let work = &self.home.work;
        let projects = self.find_projects(name);
        let features = work
            .tools
            .store
            .features()
            .map_err(|error| CannotAsk::Records(error.to_string()))?;

        Ok(Disconnection {
            id: Uuid::new_v4().to_string(),
            name: name.clone(),
            github: repository.github.clone(),
            address: format!("https://{}/{}", self.github_host, repository.github),
            unfinished_features: features
                .iter()
                .filter(|feature| projects.contains(&feature.project) && feature.state.is_unfinished())
                .count(),
            running_agents: work.count_running_in(&projects),
            folder: find_kept_folder(&layout.root, name).display().to_string(),
            state: DisconnectionState::Asked,
        })
    }

    /// The repository's work goes on whenever it stays, and everything is back as it was when a step failed.
    async fn disconnect(&self, name: &str, called_off: oneshot::Receiver<()>) -> Result<(), DisconnectError> {
        let work = &self.home.work;
        let projects = self.find_projects(name);
        work.hold(&projects);
        let left = match self.wait_for_agents(&projects, called_off).await {
            Ok(()) => self.take_out(name).await,
            Err(called_off) => Err(called_off),
        };
        work.let_go(&projects);

        left
    }

    /// Waits until none of the repository's agents is at work and the coordinator's answer under way has
    /// ended, which the owner can call off until then.
    async fn wait_for_agents(
        &self,
        projects: &[String],
        mut called_off: oneshot::Receiver<()>,
    ) -> Result<(), DisconnectError> {
        let stopping = async {
            loop {
                let running = self.home.work.count_running_in(projects);
                self.note_running(running);
                if running == 0 {
                    break;
                }
                tokio::time::sleep(LOOK_AT_AGENTS_EVERY).await;
            }
            self.wait_for_answer().await;
        };
        tokio::select! {
            () = stopping => {}
            Ok(()) = &mut called_off => return Err(DisconnectError::CalledOff),
        }
        {
            let mut requests = self.lock();
            if called_off.try_recv().is_ok() {
                return Err(DisconnectError::CalledOff);
            }
            if let Some(disconnection) = &mut requests.disconnection {
                disconnection.state = DisconnectionState::Disconnecting;
            }
        }
        self.events.publish_live(OfficeEvent::DisconnectionChanged);

        Ok(())
    }

    /// The coordinator may be answering from the repository's folder, where every program is ended next.
    async fn wait_for_answer(&self) {
        if tokio::time::timeout(ANSWER_PATIENCE, self.turns.wait_until_free())
            .await
            .is_err()
        {
            tracing::info!("the coordinator still answers, so the repository doesn't wait any longer");
        }
    }

    /// Moves the repository's folder aside and has everyone in the office go on without it. Once the journal is
    /// committed nothing can be put back, so what fails after that is only logged and the owner is still told.
    async fn take_out(&self, name: &str) -> Result<(), DisconnectError> {
        let root = &self.home.layout.root;
        stop_leftover_programs(&root.join(REPOSITORIES_DIRECTORY).join(name)).await;
        let mut journal = begin_journal(root)?;
        let removed = remove_repository(&self.programs, root, name, &mut journal).await;
        let taken = removed.and_then(|kept| {
            let view = self.home.read()?;
            journal.commit()?;
            Ok((kept, view))
        });
        let (kept, view) = match taken {
            Ok(taken) => taken,
            Err(cause) => {
                return Err(match journal.undo_all() {
                    Ok(()) => cause,
                    Err(problem) => DisconnectError::NotPutBack {
                        cause: Box::new(cause),
                        problem,
                    },
                });
            }
        };

        if let Err(error) = commit_removed_repository(&self.programs, root, name).await {
            tracing::warn!(%error, "the repository's leaving isn't committed in the office's folder");
        }
        if let Err(error) = self.home.show(view) {
            tracing::warn!(%error, "the repository is out, but the pages don't show the office without it yet");
        }
        self.home
            .work
            .tools
            .tell_owner(OwnerNote::reply(describe_disconnected(name, &kept)));

        Ok(())
    }

    fn note_running(&self, running: usize) {
        {
            let mut requests = self.lock();
            let changed = requests
                .disconnection
                .as_mut()
                .filter(|disconnection| disconnection.running_agents != running);
            let Some(disconnection) = changed else {
                return;
            };
            disconnection.running_agents = running;
        }
        self.events.publish_live(OfficeEvent::DisconnectionChanged);
    }

    fn find_projects(&self, name: &str) -> Vec<String> {
        self.home
            .work
            .tools
            .projects()
            .offices
            .iter()
            .filter(|(_, office)| office.name == name)
            .map(|(project, _)| project.clone())
            .collect()
    }

    fn lock(&self) -> MutexGuard<'_, HomeRequests> {
        self.requests.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
