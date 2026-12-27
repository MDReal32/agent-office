use std::path::{Path, PathBuf};

use crate::work::repository::project_repository::ProjectRepository;

/// The work folders of every other project, of this office and of the others on this machine: an agent
/// knows only its own project.
pub fn find_others_folders<'a>(
    own: &ProjectRepository,
    projects: impl Iterator<Item = &'a ProjectRepository>,
) -> Vec<PathBuf> {
    let configured = projects
        .filter(|project| project.name != own.name)
        .map(|project| canonical(&project.folder));
    let mut others: Vec<PathBuf> = configured.collect();
    let office = own.folder.parent();
    for folder in [Some(own.folder.as_path()), office].into_iter().flatten() {
        others.extend(list_siblings(folder));
    }
    others.sort();
    others.dedup();

    others
}

fn list_siblings(folder: &Path) -> Vec<PathBuf> {
    let own = canonical(folder);
    let Some(entries) = own.parent().and_then(|parent| std::fs::read_dir(parent).ok()) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && *path != own)
        .collect()
}

/// By its canonical path, which the sandbox goes by, also before the folder is there.
fn canonical(folder: &Path) -> PathBuf {
    folder.canonicalize().unwrap_or_else(|_| {
        folder
            .parent()
            .and_then(|parent| parent.canonicalize().ok())
            .zip(folder.file_name())
            .map_or_else(|| folder.to_path_buf(), |(parent, name)| parent.join(name))
    })
}
