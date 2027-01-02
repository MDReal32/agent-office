use serde::{Deserialize, Serialize};

use super::chosen_stop::ChosenStop;
use super::limit_window::LimitWindow;

/// The stops the owner chose, a window without one keeping the usual.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChosenStops {
    pub five_hour: Option<ChosenStop>,
    pub weekly: Option<ChosenStop>,
}

impl ChosenStops {
    pub fn set(&mut self, window: LimitWindow, stop: Option<ChosenStop>) {
        match window {
            LimitWindow::FiveHour => self.five_hour = stop,
            LimitWindow::Weekly => self.weekly = stop,
        }
    }
}
