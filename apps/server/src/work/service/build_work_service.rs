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
use crate::work::projects::live_projects::LiveProjects;
use crate::work::projects::project_places::ProjectPlaces;
use crate::work::secrets::secret_reader_service::SecretReaderService;
use crate::work::steps::step_driver_service::StepDriverService;
use crate::work::store::cost_store_service::CostStoreService;
use crate::work::store::handoff_store_service::HandoffStoreService;
use crate::work::store::idea_store_service::IdeaStoreService;
use crate::work::store::talk_store_service::TalkStoreService;
use crate::work::store::work_store_service::WorkStoreService;
use crate::work::talk::talk_service::TalkService;
use crate::work::usage::read_chosen_stops::read_chosen_stops;
use crate::work::usage::read_full_hours::read_full_hours;
use crate::work::usage::usage_state::UsageState;
use crate::work::usage::usage_watch_service::UsageWatchService;

/// Wires the office's own work together, with a repository of its own for each project.
pub fn build_work_service(mut sources: WorkSources) -> Result<WorkService, reqwest::Error> {
    let store = WorkStoreService::new(sources.database.clone());
    let http = reqwest::Client::builder().timeout(HTTP_TIMEOUT).build()?;
    let usage = Arc::new(UsageWatchService {
        thresholds: sources.config.usage,
        chosen: Mutex::new(read_chosen_stops(&store)),
        full_hours: Mutex::new(read_full_hours(&store)),
        time_zone: sources.company.time_zone.clone(),
        store,
        clock: sources.clock.clone(),
        limits: sources.limits,
        claude: sources.claude.clone(),
        workspace_root: sources.workspace_root.clone(),
        agent_environment: sources.agent_environment.clone(),
        state: Mutex::new(UsageState::default()),
        last_failure: Mutex::default(),
    });
    let environment = Arc::new(sources.environment);
    let projects = LiveProjects::open(
        ProjectPlaces {
            office_root: sources.office_root.clone(),
            workspace_root: sources.workspace_root.clone(),
            work_directory: sources.work_directory,
            programs: sources.programs.clone(),
            environment: environment.clone(),
            worktrees: sources.config.worktrees,
        },
        std::mem::take(&mut sources.config.projects),
        sources.offices,
        sources.knows_all_projects,
    );
    let secrets = SecretReaderService {
        environment,
        workspace_root: sources.workspace_root.clone(),
        programs: sources.programs,
    };

    let talk = TalkService::new(TalkStoreService::new(sources.database.clone()), sources.clock.clone());

    Ok(WorkService::new(Arc::new(WorkTools {
        is_of_home: sources.is_of_home,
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
        log_file: sources.log_file,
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
        projects,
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
        ports: PortBook::default(),
        server_hold: ServerHold::default(),
        presence: OwnerPresence::default(),
        noted: Notify::new(),
        outgoing: Notify::new(),
        server_outdated: Notify::new(),
        clean_asked: Notify::new(),
        config: sources.config,
    })))
}
