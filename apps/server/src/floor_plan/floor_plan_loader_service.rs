use std::sync::Arc;

use super::floor_plan::FloorPlan;
use super::floor_plan_service::FloorPlanService;
use super::load_floor_plan::load_floor_plan;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::exceptions::workspace_unreadable::workspace_unreadable;
use crate::hiring::hire_store_service::HireStoreService;
use crate::workspace::office_layout::OfficeLayout;

/// Reads the floor plan from the workspace again whenever the office changes the workspace's rooms
/// or agents, showing the new plan on every open page.
#[derive(Debug)]
pub struct FloorPlanLoaderService {
    layout: Arc<OfficeLayout>,
    floor_plan: Arc<FloorPlanService>,
    events: Arc<OfficeEventBus>,
    hires: HireStoreService,
}

impl FloorPlanLoaderService {
    pub fn new(
        layout: Arc<OfficeLayout>,
        floor_plan: Arc<FloorPlanService>,
        events: Arc<OfficeEventBus>,
        hires: HireStoreService,
    ) -> Self {
        Self {
            layout,
            floor_plan,
            events,
            hires,
        }
    }

    pub fn reload(&self) -> Result<(), HttpException> {
        self.floor_plan.refurnish(self.load()?);
        self.events.publish_live(OfficeEvent::FloorPlanChanged {
            floor_plan: self.floor_plan.current(),
        });

        Ok(())
    }

    /// Refuses when the workspace can't be read as it is, so an edit is never written and then
    /// answered as failed.
    pub fn check(&self) -> Result<(), HttpException> {
        self.load().map(|_| ())
    }

    fn load(&self) -> Result<FloorPlan, HttpException> {
        let hires = self.hires.list().map_err(internal_server_error)?;

        load_floor_plan(&self.layout, hires).map_err(workspace_unreadable)
    }
}
