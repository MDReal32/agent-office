/// A markdown file's parsed YAML between its opening `---` lines, None when it has none, and the text
/// after it.
#[derive(Debug, Clone, PartialEq)]
pub struct SplitMarkdown<'a> {
    pub frontmatter: Option<serde_norway::Value>,
    pub body: &'a str,
}
