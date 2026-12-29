use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use indexmap::IndexMap;

use super::office_state::OfficeState;
use super::office_state_error::OfficeStateError;
use super::office_state_sources::OfficeStateSources;
use super::open_repository_coordinators::open_repository_coordinators;
use crate::access::hook_key::HookKey;
use crate::activity::activity_service::ActivityService;
use crate::auth::access_tokens_service::AccessTokensService;
use crate::auth::auth_service::AuthService;
use crate::auth::github_sign_ins_service::GithubSignInsService;
use crate::auth::superadmin_service::SuperadminService;
use crate::brief::brief_study_service::BriefStudyService;
use crate::brief::company_brief_service::CompanyBriefService;
use crate::brief::list_brief_places::list_brief_places;
use crate::company::read_company_facts::read_company_facts;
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
use crate::limits::limits_service::LimitsService;
use crate::mcp::mcp_server::McpServer;
use crate::office::chat_service::ChatService;
use crate::office::founder_desks_service::FounderDesksService;
use crate::roster::agent_drafter_service::AgentDrafterService;
use crate::roster::agent_files_service::AgentFilesService;
use crate::roster::office_rooms_service::OfficeRoomsService;
use crate::session::agent_conversations_service::AgentConversationsService;
use crate::session::build_agent_environment::build_agent_environment;
use crate::session::build_coordinator_role::build_coordinator_role;
use crate::session::build_home_access::build_home_access;
use crate::session::coordinator_turns::CoordinatorTurns;
use crate::session::describe_only_repository::describe_only_repository;
use crate::session::office_session_service::OfficeSessionService;
use crate::session::running_sessions::RunningSessions;
use crate::session::session_lead::SessionLead;
use crate::session::session_tools::SessionTools;
use crate::work::coordinator::build_work_instructions::build_work_instructions;
use crate::work::coordinator::describe_home::describe_home;
use crate::work::coordinator::work_server::WorkServer;
use crate::work::service::build_work_service::build_work_service;
use crate::work::service::work_sources::WorkSources;
use crate::workspace::name_office::name_office;
use crate::workspace::read_home_offices::read_home_offices;

/// The services over what the office read at start, wired together as Nest's modules wired them, with
/// the floor plan read from the workspace and the chat from the database.
pub fn build_office_state(mut sources: OfficeStateSources) -> Result<OfficeState, OfficeStateError> {
    let home = read_home_offices(&sources.layout.root, &sources.config);
    for (repository, problem) in &home.broken {
        tracing::error!(repository, problem, "nothing can be done in this repository");
    }
    sources.config.work.projects.extend(home.projects.clone());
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
    let brief_places = list_brief_places(
        &home,
        &sources.config,
        &workspace_root,
        &company,
        sources.time_zone.as_deref(),
    )
    .map_err(OfficeStateError::Company)?;
    let drafter = Arc::new(AgentDrafterService {
        workspace_root: workspace_root.clone(),
        brief_root: match brief_places.as_slice() {
            [place] => Some(place.root.clone()),
            _ => None,
        },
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
        floor_plan_loader,
        events: events.clone(),
    });
    let superadmin = Arc::new(SuperadminService::new(sources.database.clone()));
    let work = Arc::new(
        build_work_service(WorkSources {
            config: sources.config.work.clone(),
            knows_all_projects: home.broken.is_empty(),
            offices: home.by_project.clone(),
            company: company.clone(),
            office_name: name_office(&sources.config, &office_root),
            coordinator: sources.config.coordinator.agent.clone(),
            office_root: office_root.clone(),
            workspace_root: workspace_root.clone(),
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
        places: brief_places,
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
        running,
    };
    let turns = Arc::new(CoordinatorTurns::default());
    let only_office = home.only_office();
    let (coordinator_root, mut coordinator_role) = match only_office {
        Some(office) => (
            Arc::new(office.root.clone()),
            build_coordinator_role(&office.root, &office.config)?,
        ),
        None => (
            workspace_root.clone(),
            build_coordinator_role(&workspace_root, &sources.config)?,
        ),
    };
    let is_home = sources.config.office.is_some() || !sources.config.repos.is_empty();
    coordinator_role.settings = is_home.then(|| build_home_access(&office_root));
    if only_office.is_some() {
        let name = floor_plan.current().coordinator_name();
        coordinator_role.instructions = format!(
            "{}\n\n{}",
            coordinator_role.instructions,
            describe_only_repository(&office_root, name.as_deref())
        );
    }
    let mut coordinator_tools: Vec<Arc<dyn McpServer>> = Vec::new();
    let projects = &sources.config.work.projects;
    if !projects.is_empty() {
        coordinator_role.instructions = format!(
            "{}\n\n{}",
            coordinator_role.instructions,
            build_work_instructions(projects)
        );
        let has_master = only_office.is_none() && !sources.config.repos.is_empty();
        if has_master {
            coordinator_role.instructions = format!("{}\n\n{}", coordinator_role.instructions, describe_home(&home));
        }
        coordinator_tools.push(Arc::new(WorkServer {
            work: work.clone(),
            turns: turns.clone(),
            coordinators: if has_master {
                open_repository_coordinators(&home, &session_tools, &office_root)?
            } else {
                IndexMap::new()
            },
        }));
    }
    let pm = Arc::new(OfficeSessionService::new(
        SessionTools {
            workspace_root: coordinator_root,
            ..session_tools.clone()
        },
        coordinator_role,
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

    Ok(OfficeState {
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
        work,
    })
}
