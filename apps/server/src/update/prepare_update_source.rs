use std::path::PathBuf;

use super::constants::SOURCE_FOLDER;
use super::update_error::UpdateError;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::repository::repository_error::RepositoryError;

/// Brings the clone the office is built in to `commit`. What earlier builds left in ignored folders
/// stays, so the next one is quick.
pub async fn prepare_update_source(repository: &ProjectRepository, commit: &str) -> Result<PathBuf, UpdateError> {
    let source = repository.folder.join(SOURCE_FOLDER);
    let hub = repository.hub().display().to_string();
    std::fs::create_dir_all(&source)?;
    let git = async |arguments: &[&str]| repository.git(arguments, &source).await.map_err(RepositoryError::from);
    if !source.join(".git").exists() {
        git(&["init", "--quiet"]).await?;
    }
    git(&["fetch", "--quiet", "--no-tags", &hub, commit]).await?;
    git(&["checkout", "--quiet", "--force", "--detach", commit]).await?;
    git(&["clean", "--quiet", "--force", "-d"]).await?;

    Ok(source.canonicalize()?)
}
