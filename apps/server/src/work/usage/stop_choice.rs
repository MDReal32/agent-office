use serde::Deserialize;

use super::constants::{HIGHEST_STOP, LOWEST_STOP};
use super::stop_hold::StopHold;
use crate::validation::validate::Validate;

/// A stop for one window as the owner sets it on the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct StopChoice {
    pub stop_at: u8,
    pub hold: StopHold,
}

impl Validate for StopChoice {
    fn validate(&self) -> Result<(), String> {
        if !(LOWEST_STOP..=HIGHEST_STOP).contains(&self.stop_at) {
            return Err(format!("stopAt: must be from {LOWEST_STOP} to {HIGHEST_STOP}"));
        }

        Ok(())
    }
}
