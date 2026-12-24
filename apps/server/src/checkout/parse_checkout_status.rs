use super::constants::{
    BRANCH_HEADER_PREFIX, BRANCH_UPSTREAM_SEPARATOR, DETACHED_HEAD_HEADER, GONE_UPSTREAM, UNTRACKED_STATUS,
};

/// Reads the output of `git status --porcelain=v1 --branch` into the reasons the checkout is not free:
/// changes not committed, files not tracked, a detached HEAD, a branch without an upstream (or whose
/// upstream is gone) and commits not pushed. An empty list means it is free.
pub fn parse_checkout_status(output: &str) -> Vec<String> {
    let (headers, changes): (Vec<&str>, Vec<&str>) = output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .partition(|line| line.starts_with(BRANCH_HEADER_PREFIX));
    let mut reasons = Vec::new();
    if changes.iter().any(|line| !line.starts_with(UNTRACKED_STATUS)) {
        reasons.push("the checkout has uncommitted changes".to_owned());
    }
    if changes.iter().any(|line| line.starts_with(UNTRACKED_STATUS)) {
        reasons.push("the checkout has untracked files".to_owned());
    }
    let Some(branch) = headers
        .first()
        .and_then(|header| header.strip_prefix(BRANCH_HEADER_PREFIX))
    else {
        return reasons;
    };
    if branch.starts_with(DETACHED_HEAD_HEADER) {
        reasons.push("HEAD is detached".to_owned());
    } else if !branch.contains(BRANCH_UPSTREAM_SEPARATOR) || branch.ends_with(GONE_UPSTREAM) {
        reasons.push("the branch has no upstream".to_owned());
    } else if branch
        .rsplit_once('[')
        .is_some_and(|(_, tracking)| tracking.starts_with("ahead "))
    {
        reasons.push("the branch has commits that are not pushed".to_owned());
    }

    reasons
}

#[cfg(test)]
mod tests {
    use super::parse_checkout_status;

    const UNCOMMITTED: &str = "the checkout has uncommitted changes";
    const UNTRACKED: &str = "the checkout has untracked files";
    const NO_UPSTREAM: &str = "the branch has no upstream";
    const UNPUSHED: &str = "the branch has commits that are not pushed";

    #[test]
    fn finds_nothing_in_the_way_of_a_clean_branch_level_with_or_behind_its_upstream() {
        assert!(parse_checkout_status("## develop...origin/develop\n").is_empty());
        assert!(parse_checkout_status("## develop...origin/develop [behind 3]\n").is_empty());
    }

    #[test]
    fn reports_changes_not_committed_apart_from_untracked_files() {
        let header = "## develop...origin/develop";

        assert_eq!(
            parse_checkout_status(&format!("{header}\n M apps/main.ts\nA  docs/new.md\n")),
            [UNCOMMITTED]
        );
        assert_eq!(parse_checkout_status(&format!("{header}\n?? notes.md\n")), [UNTRACKED]);
        assert_eq!(
            parse_checkout_status(&format!("{header}\n M a.ts\n?? b.ts\n")),
            [UNCOMMITTED, UNTRACKED]
        );
    }

    #[test]
    fn reports_commits_that_are_not_pushed() {
        assert_eq!(
            parse_checkout_status("## feat/x...origin/feat/x [ahead 2]\n"),
            [UNPUSHED]
        );
        assert_eq!(
            parse_checkout_status("## feat/x...origin/feat/x [ahead 1, behind 4]\n"),
            [UNPUSHED]
        );
    }

    #[test]
    fn reports_a_branch_without_an_upstream_or_whose_upstream_is_gone() {
        assert_eq!(parse_checkout_status("## feat/x\n"), [NO_UPSTREAM]);
        assert_eq!(parse_checkout_status("## No commits yet on main\n"), [NO_UPSTREAM]);
        assert_eq!(
            parse_checkout_status("## feat/x...origin/feat/x [gone]\n"),
            [NO_UPSTREAM]
        );
    }

    #[test]
    fn reports_a_detached_head_and_no_upstream_besides() {
        assert_eq!(parse_checkout_status("## HEAD (no branch)\n"), ["HEAD is detached"]);
    }

    #[test]
    fn lists_every_reason_together() {
        assert_eq!(
            parse_checkout_status("## feat/x...origin/feat/x [ahead 1]\n M a.ts\n?? b.ts\n"),
            [UNCOMMITTED, UNTRACKED, UNPUSHED]
        );
    }
}
