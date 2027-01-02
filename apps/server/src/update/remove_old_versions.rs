use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::constants::{KEPT_VERSIONS, VERSIONS_FOLDER};
use super::update_service::UpdateService;

/// Removes the versions the office built before its last ones. The one that runs always stays.
pub fn remove_old_versions(updates: &UpdateService) {
    let Some(repository) = updates.tools.repository_of(&updates.config.project) else {
        return;
    };
    let folder = repository.folder.join(VERSIONS_FOLDER);
    if folder.exists()
        && let Err(error) = remove_all_but_newest(&folder, updates.running.as_deref())
    {
        tracing::warn!(%error, "old versions of the office can't be removed");
    }
}

fn remove_all_but_newest(folder: &Path, running: Option<&str>) -> std::io::Result<()> {
    let mut versions: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(folder)?
        .map(|entry| {
            let entry = entry?;
            Ok((entry.metadata()?.modified()?, entry.path()))
        })
        .collect::<std::io::Result<_>>()?;
    versions.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    for (_, version) in versions.into_iter().skip(KEPT_VERSIONS) {
        if version.file_name().and_then(|name| name.to_str()) != running {
            std::fs::remove_dir_all(version)?;
        }
    }

    Ok(())
}
