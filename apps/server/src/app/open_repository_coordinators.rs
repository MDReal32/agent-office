use std::path::{Path, PathBuf};
use std::sync::Arc;

use indexmap::IndexMap;

use crate::session::build_repository_coordinator_role::build_repository_coordinator_role;
use crate::session::lead_seat::LeadSeat;
use crate::session::lead_seats::LeadSeats;
use crate::session::office_session_service::OfficeSessionService;
use crate::session::session_error::SessionError;
use crate::session::session_lead::SessionLead;
use crate::session::session_tools::SessionTools;
use crate::workspace::constants::{HOME_STATE_DIRECTORY, REPOSITORIES_DIRECTORY};
use crate::workspace::home_offices::HomeOffices;

/// A session for the coordinator of each repository in a home, in its own repository, which starts
/// Claude Code only once the master coordinator asks something.
pub fn open_repository_coordinators(
    home: &HomeOffices,
    tools: &SessionTools,
    office_root: &Path,
) -> Result<IndexMap<String, Arc<OfficeSessionService>>, SessionError> {
    let repositories: Vec<PathBuf> = home
        .offices
        .iter()
        .map(|office| &office.name)
        .chain(home.broken.keys())
        .map(|name| office_root.join(REPOSITORIES_DIRECTORY).join(name))
        .collect();

    home.offices
        .iter()
        .map(|office| {
            let others: Vec<PathBuf> = repositories
                .iter()
                .filter(|repository| **repository != office.root)
                .cloned()
                .chain([office_root.join(HOME_STATE_DIRECTORY)])
                .collect();
            let desk = office.coordinator_desk.clone();
            let session = OfficeSessionService::new(
                tools.clone(),
                Arc::new(LeadSeats::new(LeadSeat::new(
                    Arc::new(office.root.clone()),
                    build_repository_coordinator_role(office, &others)?,
                ))),
                SessionLead {
                    actor_id: desk.clone(),
                    conversation_id: Some(desk),
                },
                Vec::new(),
                Arc::default(),
            );

            Ok((office.name.clone(), Arc::new(session)))
        })
        .collect()
}
