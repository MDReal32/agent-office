use std::path::{Component, Path};

/// Whether `path` is a path inside the workspace, relative to its root, that `..` can't lead out of.
pub fn is_workspace_path(path: &str) -> bool {
    if path.is_empty() || path.starts_with('/') || path.starts_with('\\') {
        return false;
    }

    let mut depth: i64 = 0;
    for component in Path::new(path).components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::ParentDir => depth -= 1,
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return false,
        }
        if depth < 0 {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::is_workspace_path;

    #[test]
    fn takes_paths_inside_the_workspace() {
        for path in [".claude/agents", "docs", "./docs", "docs/../src", "."] {
            assert!(is_workspace_path(path), "{path}");
        }
    }

    #[test]
    fn refuses_paths_that_lead_out_of_it() {
        for path in ["", "/etc", "..", "../elsewhere", "docs/../../elsewhere"] {
            assert!(!is_workspace_path(path), "{path}");
        }
    }
}
