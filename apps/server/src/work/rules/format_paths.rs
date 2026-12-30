/// What a rules file begins with when it is about some files only.
pub fn format_paths(paths: &[String]) -> String {
    let lines: String = paths
        .iter()
        .map(|path| format!("  - {}\n", serde_json::Value::from(path.as_str())))
        .collect();

    format!("---\npaths:\n{lines}---\n\n")
}
