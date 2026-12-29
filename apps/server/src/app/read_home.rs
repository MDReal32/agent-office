use std::path::Path;

use crate::workspace::home_offices::HomeOffices;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::read_home_offices::read_home_offices;

/// Reads the offices of a home's repositories, and adds what they work on to the office's own `config`.
pub fn read_home(office_root: &Path, config: &mut OfficeConfig) -> HomeOffices {
    let home = read_home_offices(office_root, config);
    for (repository, problem) in &home.broken {
        tracing::error!(repository, problem, "nothing can be done in this repository");
    }
    config.work.projects.extend(home.projects.clone());

    home
}
