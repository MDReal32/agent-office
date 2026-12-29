use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::Notify;

use super::constants::HTTP_TIMEOUT;
use super::work_service::WorkService;
use super::work_sources::WorkSources;
use crate::work::chat::owner_chat::OwnerChat;
use crate::work::discord::server::server_hold::ServerHold;
use crate::work::flow::work_tools::WorkTools;
use crate::work::ideas::idea_service::IdeaService;
use crate::work::owner::owner_presence::OwnerPresence;
use crate::work::platform::constants::CLICKUP_API;
use crate::work::platform::task_platform_service::TaskPlatformService;
use crate::work::ports::port_book::PortBook;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::secrets::secret_reader_service::SecretReaderService;
use crate::work::steps::find_hidden_paths::find_hidden_paths;
use crate::work::steps::step_driver_service::StepDriverService;
use crate::work::store::cost_store_service::CostStoreService;
use crate::work::store::handoff_store_service::HandoffStoreService;
use crate::work::store::idea_store_service::IdeaStoreService;
use crate::work::store::talk_store_service::TalkStoreService;
use crate::work::store::work_store_service::WorkStoreService;
use crate::work::talk::talk_service::TalkService;
use crate::work::usage::read_chosen_stops::read_chosen_stops;
use crate::work::usage::usage_state::UsageState;
use crate::work::usage::usage_watch_service::UsageWatchService;
use crate::workspace::find_project_directory::find_project_directory;

/// Wires the office's own work together, with a repository of its own for each project.
pub fn build_work_service(sources: WorkSources) -> Result<WorkService, reqwest::Error> {
    let store = WorkStoreService::new(sources.database.clone());
    let http = reqwest::Client::builder().timeout(HTTP_TIMEOUT).build()?;
    let usage = Arc::new(UsageWatchService {
        thresholds: sources.config.usage,
        chosen: Mutex::new(read_chosen_stops(&store)),
        store,
        clock: sources.clock.clone(),
        limits: sources.limits,
        claude: sources.claude.clone(),
        workspace_root: sources.workspace_root.clone(),
        agent_environment: sources.agent_environment.clone(),
        state: Mutex::new(UsageState::default()),
        last_failure: Mutex::default(),
    });
    let repositories = sources
        .config
        .projects
        .iter()
        .map(|(name, config)| {
            let repository = ProjectRepository {
                name: name.clone(),
                config: config.clone(),
                project_directory: find_project_directory(
                    &sources.office_root,
                    &sources.workspace_root,
                    name,
                    config.directory.as_deref(),
                ),
                folder: sources.work_directory.join(name),
                programs: sources.programs.clone(),
                hub_lock: tokio::sync::Mutex::default(),
                worktrees: config.worktrees.unwrap_or(sources.config.worktrees),
                shared_folder: Arc::default(),
            };
            (name.clone(), Arc::new(repository))
        })
        .collect::<indexmap::IndexMap<_, _>>();
    let checkouts: Vec<&Path> = [sources.office_root.as_path(), sources.workspace_root.as_path()]
        .into_iter()
        .chain(
            repositories
                .values()
                .map(|repository| repository.project_directory.as_path()),
        )
        .collect();
    let hidden = find_hidden_paths(&sources.environment, &checkouts);
    let secrets = SecretReaderService {
        environment: Arc::new(sources.environment),
        workspace_root: sources.workspace_root.clone(),
        programs: sources.programs,
    };

    let talk = TalkService::new(TalkStoreService::new(sources.database.clone()), sources.clock.clone());

    Ok(WorkService::new(Arc::new(WorkTools {
        knows_all_projects: sources.knows_all_projects,
        company: sources.company,
        office_name: sources.office_name,
        chat: OwnerChat::new(
            sources.events.clone(),
            sources.images,
            sources.superadmin,
            sources.coordinator.clone(),
        ),
        coordinator: sources.coordinator,
        floor_plan: sources.floor_plan.clone(),
        office_root: sources.office_root,
        workspace_root: sources.workspace_root,
        ideas: IdeaService::new(
            IdeaStoreService::new(sources.database.clone()),
            sources.clock.clone(),
            talk.moved.clone(),
        ),
        costs: CostStoreService::new(sources.database.clone()),
        handoffs: HandoffStoreService::new(sources.database.clone()),
        talk,
        store: WorkStoreService::new(sources.database),
        usage: usage.clone(),
        clock: sources.clock,
        repositories,
        offices: sources.offices,
        driver: StepDriverService {
            claude: sources.claude.clone(),
            running: sources.running,
            usage,
            floor_plan: sources.floor_plan,
            events: sources.events,
            save_grace: Duration::from_secs(sources.config.save_minutes * 60),
            run_length: Duration::from_secs(sources.config.run_minutes * 60),
        },
        claude: sources.claude,
        agent_files: sources.agent_files,
        agent_environment: sources.agent_environment,
        platform: TaskPlatformService {
            http: http.clone(),
            secrets: secrets.clone(),
            clickup_url: CLICKUP_API.to_owned(),
        },
        secrets,
        http,
        hidden,
        ports: PortBook::default(),
        server_hold: ServerHold::default(),
        presence: OwnerPresence::default(),
        noted: Notify::new(),
        outgoing: Notify::new(),
        config: sources.config,
    })))
}
