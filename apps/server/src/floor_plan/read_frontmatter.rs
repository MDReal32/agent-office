use super::split_frontmatter::split_frontmatter;

/// The parsed YAML between a markdown file's opening `---` lines, or an empty mapping when it has
/// none.
pub fn read_frontmatter(markdown: &str) -> Result<serde_norway::Value, String> {
    let frontmatter = split_frontmatter(markdown)?.frontmatter;

    Ok(frontmatter
        .filter(|value| !value.is_null())
        .unwrap_or_else(|| serde_norway::Value::Mapping(serde_norway::Mapping::new())))
}
