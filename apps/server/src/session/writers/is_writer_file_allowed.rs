use std::path::Path;

use super::resolve_path::resolve_path;

/// Whether a file lies inside one of the folders a writer may change. The path resolves against the
/// workspace root first, so `..` can't lead out of them, and then through every link on the disk, so a
/// link inside a folder can't lead out of it either.
pub fn is_writer_file_allowed(workspace_root: &Path, paths: &[String], file_path: &str) -> bool {
    if file_path.is_empty() {
        return false;
    }
    let file = resolve_path(workspace_root, file_path);

    paths.iter().any(|path| {
        let folder = resolve_path(workspace_root, path);
        is_inside(&folder, &file) && is_inside(&follow_links(&folder), &follow_links(&file))
    })
}

fn is_inside(folder: &Path, file: &Path) -> bool {
    file != folder && file.starts_with(folder)
}

/// The path with the links of its deepest part that is on the disk followed, since a file about to be
/// written is not there yet.
fn follow_links(path: &Path) -> std::path::PathBuf {
    path.ancestors()
        .find_map(|existing| {
            let real = existing.canonicalize().ok()?;
            let rest = path.strip_prefix(existing).ok()?;
            Some(if rest.as_os_str().is_empty() {
                real
            } else {
                real.join(rest)
            })
        })
        .unwrap_or_else(|| path.to_path_buf())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::is_writer_file_allowed;

    const ROOT: &str = "/workspace";

    fn paths() -> Vec<String> {
        [
            "docs/departments",
            ".claude/agents",
            "docs/06-how-we-work",
            "docs/templates",
            "docs/handoffs/departments",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    #[test]
    fn allows_a_file_inside_the_writer_folders() {
        for file_path in [
            "/workspace/docs/departments/hr/RULES.md",
            "docs/departments/qa/roles/e2e/RULES.md",
            "/workspace/.claude/agents/hr-policy.md",
            "/workspace/docs/06-how-we-work/02-agent-office/00-agent-office.md",
            "/workspace/docs/templates/job.md",
            "/workspace/docs/handoffs/departments/departments/2026-11-30-hr-policy-x.md",
            "/workspace/docs/departments/../departments/hr/README.md",
        ] {
            assert!(
                is_writer_file_allowed(Path::new(ROOT), &paths(), file_path),
                "{file_path}"
            );
        }
    }

    #[test]
    fn denies_every_other_file() {
        for file_path in [
            "/workspace/apps/server/office/src/main.ts",
            "/workspace/.claude/rules/git.md",
            "/workspace/.claude/settings.json",
            "/workspace/docs/departments",
            "/workspace/docs/departments-extra/x.md",
            "/workspace/docs/handoffs/store/x.md",
            "/workspace/docs/departments/../../.claude/hooks/department-access",
            "../outside/docs/departments/x.md",
            "/etc/passwd",
            "/workspace",
            "",
        ] {
            assert!(
                !is_writer_file_allowed(Path::new(ROOT), &paths(), file_path),
                "{file_path}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn denies_a_file_a_link_leads_out_of_the_writer_folders() {
        let workspace = tempfile::tempdir().unwrap();
        let docs = workspace.path().join("docs");
        std::fs::create_dir_all(&docs).unwrap();
        std::fs::create_dir_all(workspace.path().join("infra")).unwrap();
        std::os::unix::fs::symlink("../infra", docs.join("linked")).unwrap();
        let allowed = |file_path: &str| is_writer_file_allowed(workspace.path(), &["docs".to_owned()], file_path);

        assert!(allowed("docs/new/page.md"));
        assert!(!allowed("docs/linked/main.tf"));
    }
}
