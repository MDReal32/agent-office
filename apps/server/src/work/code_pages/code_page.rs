use super::find_backticked_paths::find_backticked_paths;
use super::is_plain_path::is_plain_path;

const CHECKED_AT: &str = "Checked at:";
const COVERS: &str = "Covers:";

/// One page on a part of the code, as it describes itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CodePage {
    /// Where the page is in the clone, such as `docs/code/work.md`.
    pub path: String,
    pub title: Option<String>,
    pub summary: Option<String>,
    /// The commit the page was last checked against.
    pub checked_at: Option<String>,
    /// The files and folders of the part the page describes.
    pub covers: Vec<String>,
    /// The files and folders the page names: those it covers that are plain paths, and the plain paths with
    /// a `/` it writes in backticks.
    pub named_files: Vec<String>,
}

impl CodePage {
    /// Reads the summary and the `Checked at` and `Covers` lines from the page's head: the lines after its
    /// first `# ` title, up to the next heading. The paths it names come from the whole page.
    pub fn parse(path: &str, text: &str) -> Self {
        let mut lines = text.lines().map(str::trim);
        let title = lines.by_ref().find_map(|line| line.strip_prefix("# ")).map(str::trim);
        let head: Vec<&str> = if title.is_some() {
            lines.take_while(|line| !line.starts_with('#')).collect()
        } else {
            Vec::new()
        };
        let value = |line: &str| line.trim().trim_matches('`').trim().to_owned();
        let summary = head
            .iter()
            .find(|line| !line.is_empty() && !line.starts_with(CHECKED_AT) && !line.starts_with(COVERS));
        let checked_at = head
            .iter()
            .find_map(|line| line.strip_prefix(CHECKED_AT))
            .map(value)
            .filter(|commit| !commit.is_empty());
        let covers: Vec<String> = head
            .iter()
            .find_map(|line| line.strip_prefix(COVERS))
            .map(|paths| paths.split(',').map(value).filter(|path| !path.is_empty()).collect())
            .unwrap_or_default();
        let mut named_files: Vec<String> = Vec::new();
        let named = covers
            .iter()
            .map(String::as_str)
            .filter(|path| is_plain_path(path))
            .chain(find_backticked_paths(text));
        for file in named {
            if !named_files.iter().any(|known| known == file) {
                named_files.push(file.to_owned());
            }
        }

        Self {
            path: path.to_owned(),
            title: title.filter(|title| !title.is_empty()).map(str::to_owned),
            summary: summary.map(|summary| (*summary).to_owned()),
            checked_at,
            covers,
            named_files,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CodePage;

    #[test]
    fn reads_a_whole_page() {
        let text = "# The work loop\n\nTakes a task's next step in its clone and hands it to an agent.\n\nChecked at: `1a2b3c4`\nCovers: apps/server/src/work/flow, `docs/06-own-work.md`, apps/*/Cargo.toml\n\n## What it does\n\nIt starts in `apps/server/src/work/flow/take_step.rs` and merges into `agent-office/integration`.\n\n## Watch out\n\nSee `docs/06-own-work.md` and https://example.org/work.\n";

        let page = CodePage::parse("docs/code/work.md", text);

        assert_eq!(
            page,
            CodePage {
                path: "docs/code/work.md".to_owned(),
                title: Some("The work loop".to_owned()),
                summary: Some("Takes a task's next step in its clone and hands it to an agent.".to_owned()),
                checked_at: Some("1a2b3c4".to_owned()),
                covers: vec![
                    "apps/server/src/work/flow".to_owned(),
                    "docs/06-own-work.md".to_owned(),
                    "apps/*/Cargo.toml".to_owned(),
                ],
                named_files: vec![
                    "apps/server/src/work/flow".to_owned(),
                    "docs/06-own-work.md".to_owned(),
                    "apps/server/src/work/flow/take_step.rs".to_owned(),
                    "agent-office/integration".to_owned(),
                ],
            }
        );
    }

    #[test]
    fn reads_a_page_without_a_commit() {
        let page = CodePage::parse(
            "docs/code/list.md",
            "# The list\nHow the wish list is kept.\nCovers: src/list\n\n## What it does\n\nChecked at: 1a2b3c4\n",
        );

        assert_eq!(page.summary.as_deref(), Some("How the wish list is kept."));
        assert_eq!(page.checked_at, None);
        assert_eq!(page.covers, ["src/list"]);
    }

    #[test]
    fn reads_a_page_without_a_summary() {
        let page = CodePage::parse(
            "docs/code/list.md",
            "# The list\n\nChecked at: 1a2b3c4\nCovers: src/list\n\n## What it does\n\nHow the wish list is kept.\n",
        );

        assert_eq!(page.title.as_deref(), Some("The list"));
        assert_eq!(page.summary, None);
        assert_eq!(page.checked_at.as_deref(), Some("1a2b3c4"));
    }

    #[test]
    fn finds_no_head_in_a_page_without_a_title() {
        let page = CodePage::parse(
            "docs/code/list.md",
            "How the wish list is kept.\nChecked at: 1a2b3c4\nCovers: src/list\n",
        );

        assert_eq!(page.title, None);
        assert_eq!(page.summary, None);
        assert_eq!(page.checked_at, None);
        assert!(page.covers.is_empty());
    }

    #[test]
    fn reads_nothing_from_an_empty_page() {
        let page = CodePage::parse("docs/code/empty.md", "");

        assert_eq!(page.title, None);
        assert_eq!(page.summary, None);
        assert!(page.named_files.is_empty());
    }
}
