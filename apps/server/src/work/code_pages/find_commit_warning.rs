use std::path::Path;

use super::code_page::CodePage;
use super::find_changed_files::find_changed_files;
use super::is_commit_id::is_commit_id;
use super::page_warning::PageWarning;
use crate::programs::program_error::ProgramError;
use crate::work::repository::project_repository::ProjectRepository;

/// What the page's `Checked at` commit says against it: that it names none, that the history of the clone's
/// `HEAD` doesn't have it, or which files it covers changed since. When git can't be run, that is logged
/// and the page gets no warning for it.
pub async fn find_commit_warning(repository: &ProjectRepository, clone: &Path, page: &CodePage) -> Option<PageWarning> {
    let Some(commit) = page.checked_at.as_deref() else {
        return Some(PageWarning::NoCommit);
    };
    if !is_commit_id(commit) {
        return Some(PageWarning::UnknownCommit(commit.to_owned()));
    }
    match repository
        .git(&["merge-base", "--is-ancestor", commit, "HEAD"], clone)
        .await
    {
        Ok(_) => {}
        Err(ProgramError::Failed { .. }) => return Some(PageWarning::UnknownCommit(commit.to_owned())),
        Err(error) => {
            tracing::warn!(%error, page = page.path, "a page of the code can't be checked against its commit");
            return None;
        }
    }

    match find_changed_files(repository, clone, page, commit).await {
        Ok(files) if files.is_empty() => None,
        Ok(files) => Some(PageWarning::Changed(files)),
        Err(error) => {
            tracing::warn!(%error, page = page.path, "the changes since a page of the code was checked can't be read");
            None
        }
    }
}
