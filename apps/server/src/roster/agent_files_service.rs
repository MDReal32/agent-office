use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};

use super::agent_edit::AgentEdit;
use super::agent_file::AgentFile;
use super::constants::{HR_AGENT_ID, RESERVED_AGENT_PREFIXES};
use super::department_seat::DepartmentSeat;
use super::exceptions::agent_built_in::agent_built_in;
use super::exceptions::agent_changed_elsewhere::agent_changed_elsewhere;
use super::exceptions::agent_exists::agent_exists;
use super::exceptions::agent_id_reserved::agent_id_reserved;
use super::exceptions::agent_not_found::agent_not_found;
use super::office_rooms_service::OfficeRoomsService;
use super::read_agent_file::read_agent_file;
use super::roster_agent::RosterAgent;
use super::write_agent_file::write_agent_file;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::exceptions::workspace_unreadable::workspace_unreadable;
use crate::floor_plan::constants::AGENT_FILE_EXTENSION;
use crate::floor_plan::floor_plan_loader_service::FloorPlanLoaderService;
use crate::floor_plan::list_agent_files::list_agent_files;

/// Adds, changes and removes the workspace's agent files, a new one as `<id>.md` in its agents
/// folder, and shows each change on the floor plan at once.
#[derive(Debug)]
pub struct AgentFilesService {
    agents_directory: PathBuf,
    coordinator: String,
    rooms: Arc<OfficeRoomsService>,
    floor_plan_loader: Arc<FloorPlanLoaderService>,
    edits: Mutex<()>,
}

impl AgentFilesService {
    pub fn new(
        agents_directory: PathBuf,
        coordinator: String,
        rooms: Arc<OfficeRoomsService>,
        floor_plan_loader: Arc<FloorPlanLoaderService>,
    ) -> Self {
        Self {
            agents_directory,
            coordinator,
            rooms,
            floor_plan_loader,
            edits: Mutex::new(()),
        }
    }

    pub fn list(&self) -> Result<Vec<RosterAgent>, HttpException> {
        Ok(self.read_all()?.into_iter().map(|file| file.agent).collect())
    }

    pub fn create(&self, agent: RosterAgent) -> Result<RosterAgent, HttpException> {
        let _edit = self.start_edit()?;
        let agent = RosterAgent::with_changes(agent.id.clone(), agent.changes().trimmed());
        self.check_new_id(&agent.id)?;
        std::fs::create_dir_all(&self.agents_directory).map_err(internal_server_error)?;
        write_agent_file(&self.agent_path(&agent.id), &agent, &serde_norway::Mapping::new())?;
        self.floor_plan_loader.reload()?;

        Ok(agent)
    }

    /// Refuses an id kept for the office's own desks or the coordinator, or one an agent file has.
    pub fn check_new_id(&self, agent_id: &str) -> Result<(), HttpException> {
        let is_reserved = agent_id == self.coordinator
            || RESERVED_AGENT_PREFIXES
                .iter()
                .any(|prefix| agent_id.starts_with(prefix));
        if is_reserved {
            return Err(agent_id_reserved(agent_id));
        }
        if self.agent_path(agent_id).exists() || self.read_all()?.iter().any(|file| file.agent.id == agent_id) {
            return Err(agent_exists(agent_id));
        }

        Ok(())
    }

    /// Seats the agent's department in the room picked for it and changes the agent's file, or neither
    /// when the agent is gone, or it or its room is no longer as the form that saves it opened them. Leaves the file as it
    /// is when nothing changed, since writing it settles its quotes anew.
    pub fn update(&self, agent_id: &str, edit: AgentEdit) -> Result<RosterAgent, HttpException> {
        let _edit = self.start_edit()?;
        let file = self.find(agent_id)?;
        let saved = file.agent.changes().trimmed();
        let changes = edit.agent.trimmed();
        let replaced = edit.replaces.agent.trimmed();
        if saved != changes && saved != replaced {
            return Err(agent_changed_elsewhere(agent_id));
        }
        self.rooms.seat_agent(
            agent_id,
            DepartmentSeat {
                room_id: edit.room_id.as_deref(),
                department: changes.department.as_deref(),
            },
            DepartmentSeat {
                room_id: edit.replaces.room_id.as_deref(),
                department: replaced.department.as_deref(),
            },
        )?;
        let is_changed = saved != changes;
        let agent = RosterAgent::with_changes(agent_id.to_owned(), changes);
        if !is_changed {
            return Ok(agent);
        }
        write_agent_file(&file.path, &agent, &file.frontmatter)?;
        self.floor_plan_loader.reload()?;

        Ok(agent)
    }

    /// Refuses the office's system agents, without which it can't work: HR and the coordinator.
    pub fn remove(&self, agent_id: &str) -> Result<(), HttpException> {
        let _edit = self.start_edit()?;
        if agent_id == HR_AGENT_ID || agent_id == self.coordinator {
            return Err(agent_built_in(agent_id));
        }
        std::fs::remove_file(self.find(agent_id)?.path).map_err(internal_server_error)?;

        self.floor_plan_loader.reload()
    }

    fn find(&self, agent_id: &str) -> Result<AgentFile, HttpException> {
        self.read_all()?
            .into_iter()
            .find(|file| file.agent.id == agent_id)
            .ok_or_else(|| agent_not_found(agent_id))
    }

    fn agent_path(&self, agent_id: &str) -> PathBuf {
        self.agents_directory.join(format!("{agent_id}.{AGENT_FILE_EXTENSION}"))
    }

    fn read_all(&self) -> Result<Vec<AgentFile>, HttpException> {
        list_agent_files(&self.agents_directory)
            .map_err(internal_server_error)?
            .iter()
            .map(|path| read_agent_file(path).map_err(workspace_unreadable))
            .collect()
    }

    /// Holds the other edits back until this one is written, so a check always sees the files as
    /// the edit before it left them, and refuses to edit a workspace that can't be read.
    fn start_edit(&self) -> Result<MutexGuard<'_, ()>, HttpException> {
        let edit = self.edits.lock().map_err(internal_server_error)?;
        self.floor_plan_loader.check()?;

        Ok(edit)
    }
}
