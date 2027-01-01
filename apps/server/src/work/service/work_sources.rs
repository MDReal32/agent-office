use std::path::PathBuf;
use std::sync::Arc;

use indexmap::IndexMap;

use crate::auth::superadmin_service::SuperadminService;
use crate::claude::claude_starter::ClaudeStarter;
use crate::company::company_facts::CompanyFacts;
use crate::database::office_database::OfficeDatabase;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::history::chat_image_store_service::ChatImageStoreService;
use crate::limits::limits_service::LimitsService;
use crate::programs::program_runner::ProgramRunner;
use crate::roster::agent_files_service::AgentFilesService;
use crate::session::running_sessions::RunningSessions;
use crate::settings::environment::Environment;
use crate::work::clock::Clock;
use crate::workspace::repository_office::RepositoryOffice;
use crate::workspace::work_config::WorkConfig;

/// What the office's own work is built from, most of it shared with the rest of the office.
#[derive(Debug)]
pub struct WorkSources {
    pub config: WorkConfig,
    /// Whether `office.yml` is an office home's, where repositories are connected and disconnected while
    /// the office runs, also once none is left.
    pub is_of_home: bool,
    /// Whether every repository of the home could be read, so a project that isn't in the config is gone.
    pub knows_all_projects: bool,
    /// The office of the repository each project belongs to, in an office home.
    pub offices: IndexMap<String, Arc<RepositoryOffice>>,
    pub company: Arc<CompanyFacts>,
    /// What the office is called where it leaves its mark.
    pub office_name: String,
    pub coordinator: String,
    pub workspace_root: Arc<PathBuf>,
    /// The folder whose office this is: the workspace itself, or the home it is in.
    pub office_root: PathBuf,
    /// What the office writes down of itself.
    pub log_file: PathBuf,
    /// Where the office keeps its own copies of the projects.
    pub work_directory: PathBuf,
    pub database: OfficeDatabase,
    pub clock: Clock,
    pub environment: Environment,
    pub agent_environment: Arc<Environment>,
    pub claude: ClaudeStarter,
    pub programs: ProgramRunner,
    pub running: RunningSessions,
    pub limits: Arc<LimitsService>,
    pub floor_plan: Arc<FloorPlanService>,
    pub events: Arc<OfficeEventBus>,
    pub agent_files: Arc<AgentFilesService>,
    pub images: ChatImageStoreService,
    pub superadmin: SuperadminService,
}
