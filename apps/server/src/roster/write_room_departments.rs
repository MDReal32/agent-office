use std::path::Path;
use std::str::FromStr;

use yaml_edit::Document;

use super::roster_room::RosterRoom;
use super::set_room_departments::set_room_departments;
use crate::exceptions::http_exception::HttpException;
use crate::exceptions::internal_server_error::internal_server_error;

/// Writes a room's departments into the `office.yml` at `config_file`, keeping the rest of the file,
/// its comments included, as it was.
pub fn write_room_departments(config_file: &Path, room: &RosterRoom) -> Result<(), HttpException> {
    let text = std::fs::read_to_string(config_file).map_err(internal_server_error)?;
    let document = Document::from_str(&text).map_err(internal_server_error)?;
    set_room_departments(&document, room)?;

    std::fs::write(config_file, document.to_string()).map_err(internal_server_error)
}
