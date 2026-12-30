use std::sync::Arc;

use super::connect_error::ConnectError;
use super::home_view::HomeView;
use crate::app::open_repository_coordinators::open_repository_coordinators;
use crate::app::read_home::read_home;
use crate::app::seat_master::seat_master;
use crate::brief::brief_places::BriefPlaces;
use crate::brief::list_brief_places::list_brief_places;
use crate::company::company_facts::CompanyFacts;
use crate::events::office_event::OfficeEvent;
use crate::floor_plan::floor_plan_loader_service::FloorPlanLoaderService;
use crate::session::lead_seats::LeadSeats;
use crate::session::session_tools::SessionTools;
use crate::work::coordinator::repository_coordinators::RepositoryCoordinators;
use crate::work::service::work_service::WorkService;
use crate::workspace::load_office_config::load_office_config;
use crate::workspace::office_layout::OfficeLayout;

/// Reads an office home again while the office runs, so that a repository it was given is worked in at
/// once. Agents at work go on as they were.
#[derive(Debug)]
pub struct HomeReaderService {
    pub layout: Arc<OfficeLayout>,
    pub company: Arc<CompanyFacts>,
    pub time_zone: Option<String>,
    pub floor_plan_loader: Arc<FloorPlanLoaderService>,
    pub brief_places: Arc<BriefPlaces>,
    pub coordinators: Arc<RepositoryCoordinators>,
    /// Where the coordinator who talks with the owner works.
    pub master: Arc<LeadSeats>,
    pub session_tools: SessionTools,
    pub work: Arc<WorkService>,
}

impl HomeReaderService {
    /// Reads all that changes with the home's repositories, and changes nothing yet.
    pub fn read(&self) -> Result<HomeView, ConnectError> {
        let OfficeLayout {
            root, workspace_root, ..
        } = self.layout.as_ref();
        let mut config = load_office_config(&self.layout.config_file)?;
        let home = read_home(root, &mut config);
        self.floor_plan_loader
            .check()
            .map_err(|error| ConnectError::Unreadable(error.message))?;
        let brief_places = list_brief_places(&home, &config, workspace_root, &self.company, self.time_zone.as_deref())
            .map_err(ConnectError::Unreadable)?;
        let coordinators = if home.has_master(&config) {
            open_repository_coordinators(&home, &self.session_tools, root)?
        } else {
            Default::default()
        };
        let name = self.session_tools.floor_plan.current().coordinator_name();
        let seat = seat_master(&home, &config, root, workspace_root, name.as_deref())?;

        Ok(HomeView {
            home,
            projects: config.work.projects,
            brief_places,
            coordinators,
            seat,
        })
    }

    /// Has everyone go by `view` from now on.
    pub fn show(&self, view: HomeView) -> Result<(), ConnectError> {
        let known: Vec<String> = self.work.tools.projects().configs.keys().cloned().collect();
        let newcomers = view
            .projects
            .keys()
            .filter(|project| !known.contains(project))
            .cloned()
            .collect();
        self.work.expect_newcomers(newcomers);
        self.work
            .tools
            .projects
            .replace(view.projects, view.home.by_project, view.home.broken.is_empty());
        self.brief_places.replace(view.brief_places);
        self.coordinators.replace(view.coordinators);
        self.master.give(view.seat);
        self.session_tools.events.publish(OfficeEvent::BriefChanged);
        self.work.tools.server_outdated.notify_one();
        self.work.wake.notify_one();

        self.floor_plan_loader
            .reload()
            .map_err(|error| ConnectError::Unreadable(error.message))
    }
}
