use std::path::PathBuf;
use std::sync::Arc;

use tokio::sync::Notify;

use crate::claude::claude_starter::ClaudeStarter;
use crate::company::company_facts::CompanyFacts;
use crate::floor_plan::floor_plan_service::FloorPlanService;
use crate::roster::agent_files_service::AgentFilesService;
use crate::settings::environment::Environment;
use crate::work::chat::owner_chat::OwnerChat;
use crate::work::clock::Clock;
use crate::work::discord::server::server_hold::ServerHold;
use crate::work::ideas::idea_service::IdeaService;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::owner::owner_presence::OwnerPresence;
use crate::work::platform::task_platform_service::TaskPlatformService;
use crate::work::ports::port_book::PortBook;
use crate::work::projects::known_projects::KnownProjects;
use crate::work::projects::live_projects::LiveProjects;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::secrets::secret_reader_service::SecretReaderService;
use crate::work::steps::step_driver_service::StepDriverService;
use crate::work::store::cost_store_service::CostStoreService;
use crate::work::store::handoff_store_service::HandoffStoreService;
use crate::work::store::work_store_service::WorkStoreService;
use crate::work::talk::talk_service::TalkService;
use crate::work::tasks::task_state::TaskState;
use crate::work::tasks::work_task::WorkTask;
use crate::work::text::hide_secrets::hide_secrets;
use crate::work::usage::usage_watch_service::UsageWatchService;
use crate::workspace::repository_office::RepositoryOffice;
use crate::workspace::work_config::WorkConfig;

/// What every step of the office's own work needs.
#[derive(Debug)]
pub struct WorkTools {
    /// The office's own settings. Which projects it has is in `projects`.
    pub config: WorkConfig,
    /// Whether `office.yml` is an office home's, where repositories are connected and disconnected while
    /// the office runs, also once none is left.
    pub is_of_home: bool,
    pub projects: LiveProjects,
    pub company: Arc<CompanyFacts>,
    /// What the office is called where it leaves its mark.
    pub office_name: String,
    pub coordinator: String,
    pub floor_plan: Arc<FloorPlanService>,
    /// The folder whose office this is: the workspace itself, or the home it is in.
    pub office_root: PathBuf,
    pub workspace_root: Arc<PathBuf>,
    pub log_file: PathBuf,
    pub store: WorkStoreService,
    pub handoffs: HandoffStoreService,
    pub costs: CostStoreService,
    pub talk: TalkService,
    pub ideas: IdeaService,
    pub usage: Arc<UsageWatchService>,
    pub clock: Clock,
    pub driver: StepDriverService,
    pub claude: ClaudeStarter,
    pub agent_files: Arc<AgentFilesService>,
    pub agent_environment: Arc<Environment>,
    pub platform: TaskPlatformService,
    pub secrets: SecretReaderService,
    pub http: reqwest::Client,
    pub chat: OwnerChat,
    /// The Discord server the bot keeps off while it isn't this office's.
    pub server_hold: ServerHold,
    pub presence: OwnerPresence,
    /// Wakes whoever posts to the owner in the chat when there is something to tell.
    pub noted: Notify,
    /// Wakes whoever writes to the owner in Discord when the chat has something new.
    pub outgoing: Notify,
    /// Tells whoever keeps the Discord server that the projects changed.
    pub server_outdated: Notify,
    /// Tells whoever keeps the Discord server that the owner asked for a clean of it.
    pub clean_asked: Notify,
    pub ports: PortBook,
}

impl WorkTools {
    /// The projects as they are now.
    pub fn projects(&self) -> Arc<KnownProjects> {
        self.projects.current()
    }

    /// Whether the office works on projects: it has some, or it is an office home, which can get them while
    /// it runs.
    pub fn has_work(&self) -> bool {
        self.is_of_home || !self.projects().configs.is_empty()
    }

    pub fn repository_of(&self, project: &str) -> Option<Arc<ProjectRepository>> {
        self.projects().repositories.get(project).cloned()
    }

    /// The office of the repository a project belongs to, in an office home.
    pub fn office_of(&self, project: &str) -> Option<Arc<RepositoryOffice>> {
        self.projects().offices.get(project).cloned()
    }

    /// Changes a task whose step is under way, unless the owner cancelled it meanwhile, and answers
    /// whether it still was.
    pub fn change_running(&self, task_id: i64, change: impl FnOnce(&mut WorkTask)) -> rusqlite::Result<bool> {
        let mut was_running = false;
        self.store.change_task(task_id, |task| {
            was_running = task.state == TaskState::Running;
            if was_running {
                change(task);
            }
        })?;

        Ok(was_running)
    }

    /// Leaves a note for the owner, which goes out when its kind may.
    pub fn tell_owner(&self, note: OwnerNote) {
        let note = OwnerNote {
            text: hide_secrets(&note.text),
            created_at: self.clock.now(),
            ..note
        };
        if let Err(error) = self.store.add_note(note) {
            tracing::error!(%error, "a note for the owner can't be kept");
        }
        self.noted.notify_one();
    }

    /// Counts what an agent used to its project. A run that was cut off before its first answer cost
    /// something too, but Claude Code doesn't say what.
    pub fn note_cost(&self, project: &str, cost_usd: f64) {
        if cost_usd <= 0.0 {
            return;
        }
        if let Err(error) = self.costs.note(project, self.clock.now(), cost_usd) {
            tracing::error!(%error, "what a run cost can't be kept");
        }
    }

    /// The company's day, as `2026-12-25`.
    pub fn today(&self) -> String {
        self.company_time().date().to_string()
    }

    pub fn company_time(&self) -> jiff::ZonedDateTime {
        let time_zone = jiff::tz::TimeZone::get(&self.company.time_zone).unwrap_or(jiff::tz::TimeZone::UTC);
        let now = jiff::Timestamp::from_second(self.clock.now()).unwrap_or(jiff::Timestamp::UNIX_EPOCH);

        now.to_zoned_datetime(time_zone)
    }
}
