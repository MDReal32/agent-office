/// Whether a repository's path is one of `roots` or inside it, whatever its case, since a disk that
/// ignores case would take `E2E/a.ts` for `e2e/a.ts`.
pub fn is_under(path: &str, roots: &[String]) -> bool {
    let path = path.to_lowercase();

    roots.iter().any(|root| {
        let root = root.trim_start_matches("./").trim_end_matches('/').to_lowercase();
        path == root || path.strip_prefix(&root).is_some_and(|rest| rest.starts_with('/'))
    })
}

#[cfg(test)]
mod tests {
    use super::is_under;

    #[test]
    fn knows_what_lies_in_a_folder() {
        let roots = ["e2e/".to_owned(), "tests/smoke.spec.ts".to_owned()];

        for path in ["e2e", "e2e/a.spec.ts", "E2E/a.spec.ts", "tests/smoke.spec.ts"] {
            assert!(is_under(path, &roots), "{path}");
        }
        for path in ["e2e-notes.md", "src/e2e/a.ts", "tests/other.ts"] {
            assert!(!is_under(path, &roots), "{path}");
        }
    }
}
