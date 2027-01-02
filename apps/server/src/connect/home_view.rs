use std::sync::Arc;

use indexmap::IndexMap;

use crate::brief::brief_place::BriefPlace;
use crate::session::lead_seat::LeadSeat;
use crate::session::office_session_service::OfficeSessionService;
use crate::workspace::home_offices::HomeOffices;
use crate::workspace::project_config::ProjectConfig;

/// All that depends on which repositories a home has, read at one moment.
#[derive(Debug)]
pub struct HomeView {
    pub home: HomeOffices,
    pub projects: IndexMap<String, ProjectConfig>,
    pub brief_places: Vec<BriefPlace>,
    pub coordinators: IndexMap<String, Arc<OfficeSessionService>>,
    /// Where the coordinator who talks with the owner works, and as what.
    pub seat: LeadSeat,
}
