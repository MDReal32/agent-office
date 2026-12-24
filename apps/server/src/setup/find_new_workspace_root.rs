use std::path::{Path, PathBuf};

use super::is_monorepo_root::is_monorepo_root;
use super::read_git_root::read_git_root;

/// Where setup creates an office for a folder that has none: the root of its git checkout, else the
/// root of its Node monorepo, else the folder itself.
pub async fn find_new_workspace_root(start_directory: &Path) -> PathBuf {
    if let Some(root) = read_git_root(start_directory).await {
        return root;
    }

    start_directory
        .ancestors()
        .find(|directory| is_monorepo_root(directory))
        .unwrap_or(start_directory)
        .to_path_buf()
}
