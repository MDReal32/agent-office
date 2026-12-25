use std::io::ErrorKind;
use std::path::Path;

use super::company_brief::CompanyBrief;
use super::constants::COMPANY_BRIEF_FILE;
use super::parse_company_brief::parse_company_brief;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;
use crate::exceptions::workspace_unreadable::workspace_unreadable;

/// The workspace's company brief, or None when it has none yet.
pub fn read_company_brief(workspace_root: &Path) -> Result<Option<CompanyBrief>, HttpException> {
    let markdown = match std::fs::read_to_string(workspace_root.join(COMPANY_BRIEF_FILE)) {
        Ok(markdown) => markdown,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(internal_server_error(error)),
    };

    parse_company_brief(&markdown)
        .map(Some)
        .map_err(|reason| workspace_unreadable(format!("{COMPANY_BRIEF_FILE}: {reason}")))
}
