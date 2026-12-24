use std::path::PathBuf;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};

use yaml_edit::Document;

use super::constants::RESERVED_ROOM_IDS;
use super::department_seat::DepartmentSeat;
use super::departments_node::departments_node;
use super::exceptions::agent_seat_changed_elsewhere::agent_seat_changed_elsewhere;
use super::exceptions::department_taken::department_taken;
use super::exceptions::room_changed_elsewhere::room_changed_elsewhere;
use super::exceptions::room_exists::room_exists;
use super::exceptions::room_id_reserved::room_id_reserved;
use super::exceptions::room_not_found::room_not_found;
use super::find_rooms_mapping::find_rooms_mapping as rooms_of;
use super::plan_department_room::plan_department_room;
use super::room_edit::RoomEdit;
use super::roster_room::RosterRoom;
use super::set_room_departments::set_room_departments;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::exceptions::workspace_unreadable::workspace_unreadable;
use crate::floor_plan::floor_plan_loader_service::FloorPlanLoaderService;
use crate::workspace::constants::OFFICE_CONFIG_FILE;
use crate::workspace::load_office_config::load_office_config;

/// Adds, changes and removes the rooms in the workspace's `office.yml`, keeping the rest of the file,
/// its comments included, as it was, and shows each change on the floor plan at once.
#[derive(Debug)]
pub struct OfficeRoomsService {
    workspace_root: Arc<PathBuf>,
    floor_plan_loader: Arc<FloorPlanLoaderService>,
    edits: Mutex<()>,
}

impl OfficeRoomsService {
    pub fn new(workspace_root: Arc<PathBuf>, floor_plan_loader: Arc<FloorPlanLoaderService>) -> Self {
        Self {
            workspace_root,
            floor_plan_loader,
            edits: Mutex::new(()),
        }
    }

    pub fn list(&self) -> Result<Vec<RosterRoom>, HttpException> {
        let config = load_office_config(&self.workspace_root).map_err(workspace_unreadable)?;

        Ok(config
            .rooms
            .into_iter()
            .map(|(id, departments)| RosterRoom { id, departments })
            .collect())
    }

    pub fn create(&self, room: RosterRoom) -> Result<RosterRoom, HttpException> {
        let _edit = self.start_edit()?;
        self.check_room(&room, None)?;
        self.edit(|document| set_room_departments(document, &room))?;

        Ok(room)
    }

    /// Renames the room in place, keeping its place in the file, and sets its departments, unless the
    /// room is no longer as the form that saves it opened it.
    pub fn update(&self, room_id: &str, edit: RoomEdit) -> Result<RosterRoom, HttpException> {
        let _edit = self.start_edit()?;
        let RoomEdit { room, replaces } = edit;
        let saved = self
            .list()?
            .into_iter()
            .find(|saved| saved.id == room_id)
            .ok_or_else(|| room_not_found(room_id))?;
        if saved == room {
            return Ok(room);
        }
        if saved != replaces {
            return Err(room_changed_elsewhere(room_id));
        }
        self.check_room(&room, Some(room_id))?;
        self.edit(|document| {
            let rooms = rooms_of(document).ok_or_else(|| room_not_found(room_id))?;
            if room.id != room_id {
                rooms.rename_key(room_id, room.id.as_str());
            }
            rooms.set(room.id.as_str(), departments_node(&room));
            Ok(())
        })?;

        Ok(room)
    }

    /// Adds an agent's department to the room picked for it, a new room when none is called that.
    /// `opened` is the seat the agent's form opened with: when the form left it alone the rooms stay as
    /// they are, and when the rooms have changed it since, the new seat is refused.
    pub fn seat_agent(
        &self,
        agent_id: &str,
        picked: DepartmentSeat<'_>,
        opened: DepartmentSeat<'_>,
    ) -> Result<(), HttpException> {
        if picked == opened {
            return Ok(());
        }
        let _edit = self.start_edit()?;
        let rooms = self.list()?;
        let Some(room) = plan_department_room(&rooms, picked.room_id, picked.department)? else {
            return Ok(());
        };
        if !opened.is_in(&rooms) {
            return Err(agent_seat_changed_elsewhere(agent_id));
        }

        self.edit(|document| set_room_departments(document, &room))
    }

    pub fn remove(&self, room_id: &str) -> Result<(), HttpException> {
        let _edit = self.start_edit()?;
        self.edit(|document| {
            rooms_of(document)
                .and_then(|rooms| rooms.remove(room_id))
                .map(|_| ())
                .ok_or_else(|| room_not_found(room_id))
        })
    }

    fn check_room(&self, room: &RosterRoom, replaced_room_id: Option<&str>) -> Result<(), HttpException> {
        if RESERVED_ROOM_IDS.contains(&room.id.as_str()) {
            return Err(room_id_reserved(&room.id));
        }
        let others: Vec<RosterRoom> = self
            .list()?
            .into_iter()
            .filter(|other| Some(other.id.as_str()) != replaced_room_id)
            .collect();
        if others.iter().any(|other| other.id == room.id) {
            return Err(room_exists(&room.id));
        }
        for department in &room.departments {
            if let Some(holder) = others.iter().find(|other| other.departments.contains(department)) {
                return Err(department_taken(department, &holder.id));
            }
        }

        Ok(())
    }

    fn edit(&self, change: impl FnOnce(&Document) -> Result<(), HttpException>) -> Result<(), HttpException> {
        let config_file = self.workspace_root.join(OFFICE_CONFIG_FILE);
        let text = std::fs::read_to_string(&config_file).map_err(internal_server_error)?;
        let document = Document::from_str(&text).map_err(workspace_unreadable)?;
        change(&document)?;
        std::fs::write(&config_file, document.to_string()).map_err(internal_server_error)?;

        self.floor_plan_loader.reload()
    }

    /// Holds the other edits back until this one is written, so a check always sees the files as
    /// the edit before it left them, and refuses to edit a workspace that can't be read.
    fn start_edit(&self) -> Result<MutexGuard<'_, ()>, HttpException> {
        let edit = self.edits.lock().map_err(internal_server_error)?;
        self.floor_plan_loader.check()?;

        Ok(edit)
    }
}
