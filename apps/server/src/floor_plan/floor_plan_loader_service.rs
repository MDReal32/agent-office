use std::path::PathBuf;
use std::sync::Arc;

use super::floor_plan_service::FloorPlanService;
use super::load_floor_plan::load_floor_plan;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

/// Reads the floor plan from the workspace again whenever the office changes the workspace's rooms
/// or agents, showing the new plan on every open page.
#[derive(Debug)]
pub struct FloorPlanLoaderService {
    workspace_root: Arc<PathBuf>,
    floor_plan: Arc<FloorPlanService>,
    events: Arc<OfficeEventBus>,
}

impl FloorPlanLoaderService {
    pub fn new(workspace_root: Arc<PathBuf>, floor_plan: Arc<FloorPlanService>, events: Arc<OfficeEventBus>) -> Self {
        Self {
            workspace_root,
            floor_plan,
            events,
        }
    }

    pub fn reload(&self) -> Result<(), HttpException> {
        self.floor_plan
            .refurnish(load_floor_plan(&self.workspace_root).map_err(internal_server_error)?);
        self.events.publish(OfficeEvent::FloorPlanChanged {
            floor_plan: self.floor_plan.current(),
        });

        Ok(())
    }
}
