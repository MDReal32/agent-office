use std::collections::BTreeMap;

use super::folder_snapshot::{differences, folder_snapshot};
use super::work_office::WorkOffice;

/// What changed in the home, without folders that were only touched and git objects nothing names.
pub fn changes_since(before: &BTreeMap<String, String>, office: &WorkOffice) -> Vec<String> {
    differences(before, &folder_snapshot(&office.home()))
        .into_iter()
        .filter(|change| {
            let is_only_touched = [": ", ".git: ", "repos: "]
                .iter()
                .any(|folder| change.starts_with(folder));

            !is_only_touched && !change.starts_with(".git/objects")
        })
        .collect()
}
