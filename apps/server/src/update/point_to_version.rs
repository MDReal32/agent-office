use std::path::Path;

use super::constants::NEWEST_LINK;
use crate::constants::OFFICE_HOME_DIRECTORY;

/// Has the link in the person's home name this version, so that who starts the office by hand gets the
/// newest one. A person's own file by that name stays.
#[cfg(unix)]
pub fn point_to_version(executable: &Path, home: &Path) -> std::io::Result<()> {
    let link = home.join(OFFICE_HOME_DIRECTORY).join(NEWEST_LINK);
    if link.exists() && !link.is_symlink() {
        return Ok(());
    }
    let unfinished = link.with_extension("new");
    crate::launch::remove_if_there::remove_if_there(&unfinished)?;
    std::os::unix::fs::symlink(executable, &unfinished)?;

    std::fs::rename(&unfinished, &link)
}

/// Windows lets only administrators make links.
#[cfg(not(unix))]
pub fn point_to_version(_executable: &Path, _home: &Path) -> std::io::Result<()> {
    Ok(())
}
