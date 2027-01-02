use super::listed_page::ListedPage;
use crate::work::text::shorten::shorten;

const SUMMARY_LIMIT: usize = 200;

/// The line of the list for one page: its path, its summary cut to a line of 200 characters, and its
/// warnings.
pub fn describe_listed_page(page: &ListedPage) -> String {
    let summary = page
        .summary
        .as_deref()
        .map(|summary| format!(": {}", shorten(summary, SUMMARY_LIMIT)))
        .unwrap_or_default();
    let warnings: Vec<String> = page.warnings.iter().map(|warning| warning.describe()).collect();
    let warnings = match warnings.as_slice() {
        [] => String::new(),
        [warning] => format!(" (warning: {warning})"),
        _ => format!(" (warnings: {})", warnings.join("; ")),
    };

    format!("- `{}`{summary}{warnings}", page.path)
}

#[cfg(test)]
mod tests {
    use super::describe_listed_page;
    use crate::work::code_pages::listed_page::ListedPage;

    #[test]
    fn cuts_a_long_summary_to_two_hundred_characters() {
        let page = ListedPage {
            path: "docs/code/list.md".to_owned(),
            summary: Some("a".repeat(250)),
            warnings: Vec::new(),
        };

        let line = describe_listed_page(&page);

        let summary = line.strip_prefix("- `docs/code/list.md`: ").unwrap();
        assert_eq!(summary.chars().count(), 200);
        assert!(summary.ends_with("a…"));
    }
}
