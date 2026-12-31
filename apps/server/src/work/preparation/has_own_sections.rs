use std::path::Path;

use crate::work::rules::constants::INSTRUCTIONS_FILE;

/// Whether the project's `CLAUDE.md` has sections that could be rules files of their own.
pub fn has_own_sections(root: &Path) -> bool {
    std::fs::read_to_string(root.join(INSTRUCTIONS_FILE))
        .is_ok_and(|text| text.lines().any(|line| line.starts_with("## ")))
}
