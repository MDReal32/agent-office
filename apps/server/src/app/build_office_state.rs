use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use indexmap::IndexMap;

use super::office_state::OfficeState;
use super::office_state_error::OfficeStateError;
use super::office_state_sources::OfficeStateSources;
use super::open_repository_coordinators::open_repository_coordinators;
use super::read_home::read_home;
use super::seat_master::seat_master;
use crate::access::hook_key::HookKey;
use crate::activity::activity_service::ActivityService;
use crate::auth::access_tokens_service::AccessTokensService;
use crate::auth::auth_service::AuthService;
use crate::auth::github_sign_ins_service::GithubSignInsService;
use crate::auth::superadmin_service::SuperadminService;
use crate::brief::brief_places::BriefPlaces;
use crate::brief::brief_study_service::BriefStudyService;
use crate::brief::company_brief_service::CompanyBriefService;
use crate::brief::list_brief_places::list_brief_places;
use crate::company::read_company_facts::read_company_facts;
use crate::connect::home_reader_service::HomeReaderService;
use crate::connect::home_requests::HomeRequests;
use crate::connect::home_server::HomeServer;
use crate::connect::repository_connector_service::RepositoryConnectorService;
use crate::connect::repository_disconnector_service::RepositoryDisconnectorService;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_loader_service::FloorPlanLoaderService;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::floor_plan::load_floor_plan::load_floor_plan;
use crate::github::find_entrance::find_entrance;
use crate::github::find_github_app::find_github_app;
use crate::hiring::hire_describer_service::HireDescriberService;
use crate::hiring::hire_pull_request_service::HirePullRequestService;
use crate::hiring::hire_store_service::HireStoreService;
use crate::hiring::hires_under_way::HiresUnderWay;
use crate::hiring::hiring_service::HiringService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::history::office_history_service::OfficeHistoryService;
use crate::launch::constants::LOG_FILE_NAME;
use crate::limits::limits_service::LimitsService;
use crate::mcp::mcp_server::McpServer;
use crate::office::chat_service::ChatService;
use crate::office::founder_desks_service::FounderDesksService;
use crate::roster::agent_drafter_service::AgentDrafterService;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::office_rooms_service::OfficeRoomsService;
use crate::session::agent_conversations_service::AgentConversationsService;
use crate::session::build_agent_environment::build_agent_environment;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::session::lead_seats::LeadSeats;
use crate::session::office_session_service::OfficeSessionService;
use crate::session::running_sessions::RunningSessions;
use crate::session::session_lead::SessionLead;
use crate::session::session_tools::SessionTools;
use crate::update::office_commit::OFFICE_COMMIT;
use crate::update::update_service::UpdateService;
use crate::work::coordinator::repository_coordinators::RepositoryCoordinators;
use crate::work::coordinator::work_server::WorkServer;
use crate::work::service::build_work_service::build_work_service;
use crate::work::service::work_sources::WorkSources;
use crate::workspace::name_office::name_office;

/// The services over what the office read at start, wired together as Nest's modules wired them, with
/// the floor plan read from the workspace and the chat from the database.
pub fn build_office_state(mut sources: OfficeStateSources) -> Result<OfficeState, OfficeStateError> {
    let home = read_home(&sources.layout.root, &mut sources.config);
    let company = Arc::new(
        read_company_facts(
            &sources.config,
            &sources.layout.workspace_root,
            sources.time_zone.as_deref(),
        )
        .map_err(OfficeStateError::Company)?,
    );
    let events = Arc::new(OfficeEventBus::default());
    let hires = HireStoreService::new(sources.database.clone());
    let floor_plan = Arc::new(FloorPlanService::new(load_floor_plan(&sources.layout, hires.list()?)?));
    let founder_desks = Arc::new(FounderDesksService::new(floor_plan.clone(), events.clone()));
    let workspace_root = Arc::new(sources.layout.workspace_root.clone());
    let office_root = sources.layout.root.clone();
    let layout = Arc::new(sources.layout);
    let floor_plan_loader = Arc::new(FloorPlanLoaderService::new(
        layout.clone(),
        floor_plan.clone(),
        events.clone(),
        hires.clone(),
    ));
    let rooms = Arc::new(OfficeRoomsService::new(layout.clone(), floor_plan_loader.clone()));
    let agent_files = Arc::new(AgentFilesService::new(
        workspace_root.join(&sources.config.agents),
        sources.config.coordinator.agent.clone(),
        rooms.clone(),
        floor_plan_loader.clone(),
    ));
    let history = OfficeHistoryService::new(sources.database.clone());
    let images = ChatImageStoreService::new(sources.database.clone());
    let chat_history = history.read_chat()?;
    images.forget_unused()?;
    let activity = Arc::new(ActivityService::new(
        floor_plan.clone(),
        events.clone(),
        images.clone(),
        &chat_history,
    ));
    let agent_environment = Arc::new(build_agent_environment(&sources.environment, &sources.settings));
    let running = RunningSessions::default();
    let limits = Arc::new(LimitsService {
        workspace_root: workspace_root.clone(),
        agent_environment: agent_environment.clone(),
        claude: sources.claude.clone(),
        running: running.clone(),
        last_reading: tokio::sync::Mutex::default(),
        last_event: std::sync::Mutex::default(),
    });
    let brief_places = Arc::new(BriefPlaces::new(
        list_brief_places(
            &home,
            &sources.config,
            &workspace_root,
            &company,
            sources.time_zone.as_deref(),
        )
        .map_err(OfficeStateError::Company)?,
    ));
    let drafter = Arc::new(AgentDrafterService {
        workspace_root: workspace_root.clone(),
        brief_places: brief_places.clone(),
        agent_environment: agent_environment.clone(),
        claude: sources.claude.clone(),
        coordinator: sources.config.coordinator.agent.clone(),
        company: company.clone(),
        agent_files: agent_files.clone(),
        rooms: rooms.clone(),
    });
    let hiring = Arc::new(HiringService {
        workspace_root: workspace_root.clone(),
        agents_directory: PathBuf::from(&sources.config.agents),
        programs: sources.programs.clone(),
        agent_files: agent_files.clone(),
        rooms: rooms.clone(),
        store: hires,
        under_way: HiresUnderWay::default(),
        describer: HireDescriberService {
            workspace_root: workspace_root.clone(),
            agent_environment: agent_environment.clone(),
            claude: sources.claude.clone(),
            agent_files: agent_files.clone(),
        },
        pull_requests: HirePullRequestService {
            workspace_root: workspace_root.clone(),
            programs: sources.programs.clone(),
        },
        floor_plan_loader: floor_plan_loader.clone(),
        events: events.clone(),
    });
    let superadmin = Arc::new(SuperadminService::new(sources.database.clone()));
    let work = Arc::new(
        build_work_service(WorkSources {
            config: sources.config.work.clone(),
            is_of_home: sources.config.is_of_home(),
            knows_all_projects: home.broken.is_empty(),
            offices: home.by_project.clone(),
            company: company.clone(),
            office_name: name_office(&sources.config, &office_root),
            coordinator: sources.config.coordinator.agent.clone(),
            office_root: office_root.clone(),
            workspace_root: workspace_root.clone(),
            log_file: layout.run_directory.join(LOG_FILE_NAME),
            work_directory: sources.work_directory,
            database: sources.database.clone(),
            clock: sources.clock,
            environment: sources.environment,
            agent_environment: agent_environment.clone(),
            claude: sources.claude.clone(),
            programs: sources.programs.clone(),
            running: running.clone(),
            limits: limits.clone(),
            floor_plan: floor_plan.clone(),
            events: events.clone(),
            agent_files: agent_files.clone(),
            images: images.clone(),
            superadmin: superadmin.as_ref().clone(),
        })
        .map_err(OfficeStateError::HttpClient)?,
    );
    let brief = Arc::new(CompanyBriefService {
        places: brief_places.clone(),
        events: events.clone(),
        studies: BriefStudyService {
            agent_environment: agent_environment.clone(),
            claude: sources.claude.clone(),
            programs: sources.programs.clone(),
        },
        usage: work.tools.usage.clone(),
        store: work.tools.store.clone(),
        queue: Mutex::default(),
    });
    let session_tools = SessionTools {
        office_root: Arc::new(office_root.clone()),
        workspace_root: workspace_root.clone(),
        agent_environment,
        claude: sources.claude,
        writers: Arc::new(sources.config.writers.clone()),
        floor_plan: floor_plan.clone(),
        events: events.clone(),
        history: history.clone(),
        images: images.clone(),
        agent_files: agent_files.clone(),
        rooms: rooms.clone(),
        work: work.tools.clone(),
        running,
    };
    let turns = Arc::new(CoordinatorTurns::default());
    let name = floor_plan.current().coordinator_name();
    let master = Arc::new(LeadSeats::new(seat_master(
        &home,
        &sources.config,
        &office_root,
        &workspace_root,
        name.as_deref(),
    )?));
    let coordinators = Arc::new(RepositoryCoordinators::new(if home.has_master(&sources.config) {
        open_repository_coordinators(&home, &session_tools, &office_root)?
    } else {
        IndexMap::new()
    }));
    let (connector, disconnector) = work
        .tools
        .is_of_home
        .then(|| {
            let home = Arc::new(HomeReaderService {
                layout: layout.clone(),
                company: company.clone(),
                time_zone: sources.time_zone,
                floor_plan_loader,
                brief_places,
                coordinators: coordinators.clone(),
                master: master.clone(),
                session_tools: session_tools.clone(),
                work: work.clone(),
            });
            let requests = Arc::new(Mutex::new(HomeRequests::default()));
            let connector = Arc::new(RepositoryConnectorService {
                home: home.clone(),
                programs: sources.programs.clone(),
                github_host: sources.settings.github_host.clone(),
                events: events.clone(),
                requests: requests.clone(),
                call_off: Mutex::default(),
            });
            let disconnector = Arc::new(RepositoryDisconnectorService {
                home,
                programs: sources.programs.clone(),
                github_host: sources.settings.github_host.clone(),
                events: events.clone(),
                requests,
                call_off: Mutex::default(),
                turns: turns.clone(),
            });

            (connector, disconnector)
        })
        .unzip();
    let mut coordinator_tools: Vec<Arc<dyn McpServer>> = Vec::new();
    if work.tools.has_work() {
        coordinator_tools.push(Arc::new(WorkServer {
            work: work.clone(),
            turns: turns.clone(),
            coordinators,
        }));
    }
    if let (Some(connector), Some(disconnector)) = (&connector, &disconnector) {
        coordinator_tools.push(Arc::new(HomeServer {
            connector: connector.clone(),
            disconnector: disconnector.clone(),
            turns: turns.clone(),
        }));
    }
    let pm = Arc::new(OfficeSessionService::new(
        session_tools.clone(),
        master,
        SessionLead {
            actor_id: sources.config.coordinator.agent.clone(),
            conversation_id: None,
        },
        coordinator_tools,
        turns,
    ));
    let chat = Arc::new(ChatService {
        floor_plan: floor_plan.clone(),
        pm: pm.clone(),
        agents: Arc::new(AgentConversationsService::new(session_tools, sources.programs)),
        superadmin: superadmin.clone(),
        work: work.clone(),
    });
    let access_tokens = Arc::new(AccessTokensService::new(sources.database.clone()));
    let auth = Arc::new(AuthService {
        access_tokens: access_tokens.clone(),
        github_sign_ins: Arc::new(GithubSignInsService::default()),
        github: Arc::new(sources.github),
        superadmin: superadmin.clone(),
        github_app: find_github_app(find_entrance(&sources.config), &sources.settings),
    });

    let updates = sources
        .config
        .office
        .as_ref()
        .and_then(|office| office.update.clone())
        .map(|config| {
            Arc::new(UpdateService {
                tools: work.tools.clone(),
                config,
                running: OFFICE_COMMIT.map(str::to_owned),
            })
        });

    Ok(OfficeState {
        layout,
        workspace_root,
        config: Arc::new(sources.config),
        company,
        settings: Arc::new(sources.settings),
        database: sources.database,
        access_tokens,
        hook_key: HookKey::generate().map_err(OfficeStateError::HookKey)?,
        activity,
        agent_files,
        superadmin,
        auth,
        brief,
        chat,
        connector,
        disconnector,
        drafter,
        events,
        floor_plan,
        founder_desks,
        hiring,
        history,
        images,
        limits,
        pm,
        rooms,
        updates,
        work,
    })
}
