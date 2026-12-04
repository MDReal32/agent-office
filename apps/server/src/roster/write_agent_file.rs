use std::path::Path;

use super::format_agent_file::format_agent_file;
use super::roster_agent::RosterAgent;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

pub fn write_agent_file(
    path: &Path,
    agent: &RosterAgent,
    frontmatter: &serde_norway::Mapping,
) -> Result<(), HttpException> {
    let text = format_agent_file(agent, frontmatter).map_err(internal_server_error)?;

    std::fs::write(path, text).map_err(internal_server_error)
}
