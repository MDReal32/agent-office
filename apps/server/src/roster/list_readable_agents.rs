use std::path::Path;

use super::read_agent_file::read_agent_file;
use super::roster_agent::RosterAgent;
use crate::floor_plan::list_agent_files::list_agent_files;

/// The agents of a folder without those whose file can't be read, which cost only themselves.
pub fn list_readable_agents(agents_directory: &Path) -> Vec<RosterAgent> {
    let files = list_agent_files(agents_directory).unwrap_or_else(|error| {
        tracing::warn!(%error, folder = %agents_directory.display(), "the agents can't be listed");
        Vec::new()
    });

    files
        .iter()
        .filter_map(|file| {
            read_agent_file(file)
                .inspect_err(|error| tracing::warn!(%error, "an agent is left out"))
                .ok()
        })
        .map(|file| file.agent)
        .collect()
}
