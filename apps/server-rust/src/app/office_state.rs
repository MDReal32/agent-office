use std::path::PathBuf;
use std::sync::Arc;

use crate::database::office_database::OfficeDatabase;
use crate::settings::office_settings::OfficeSettings;
use crate::workspace::office_config::OfficeConfig;

/// What the routes share, read once at start: the workspace, its `office.yml`, the settings and the
/// database. Nest's global providers become its fields.
#[derive(Debug, Clone)]
pub struct OfficeState {
    pub workspace_root: Arc<PathBuf>,
    pub config: Arc<OfficeConfig>,
    pub settings: Arc<OfficeSettings>,
    pub database: OfficeDatabase,
}
