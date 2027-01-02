use std::collections::BTreeSet;
use std::path::Path;

use super::code_page::CodePage;
use crate::programs::program_error::ProgramError;
use crate::work::repository::project_repository::ProjectRepository;
use crate::workspace::is_workspace_path::is_workspace_path;

const COMMIT_MARK: char = '\u{1e}';

/// The files a page covers that commits after `commit` changed, leaving out merges and the commits that
/// changed the page too, since a commit that corrects a page with its part leaves the page right. `commit`
/// must be a commit id the history has.
pub async fn find_changed_files(
    repository: &ProjectRepository,
    clone: &Path,
    page: &CodePage,
    commit: &str,
) -> Result<Vec<String>, ProgramError> {
    let covers: Vec<&str> = page
        .covers
        .iter()
        .map(String::as_str)
        .filter(|path| is_workspace_path(path))
        .collect();
    if covers.is_empty() {
        return Ok(Vec::new());
    }
    let range = format!("{commit}..HEAD");
    let mut arguments = vec![
        "-c",
        "core.quotePath=false",
        "log",
        "--no-merges",
        "--name-only",
        "--format=%x1e",
        range.as_str(),
        "--",
    ];
    arguments.extend(covers);
    arguments.push(&page.path);
    let log = repository.git(&arguments, clone).await?;
    let changed: BTreeSet<&str> = log
        .split(COMMIT_MARK)
        .map(|commit| {
            commit
                .lines()
                .map(str::trim)
                .filter(|file| !file.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|files| !files.contains(&page.path.as_str()))
        .flatten()
        .collect();

    Ok(changed.into_iter().map(str::to_owned).collect())
}
