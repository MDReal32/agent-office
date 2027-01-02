use super::describe_listed_page::describe_listed_page;
use super::listed_page::ListedPage;
use crate::reading::name_amount::name_amount;

const OPENING: &str = "Each page below describes a part of the code. Open only the pages your task needs, and when a page \
and the code differ, the code is right, so correct the page.";

/// The list of the pages of the code for a brief: one line for each page with its summary and its warnings,
/// and how many more pages the folder has. Nothing when there are no pages.
pub fn describe_code_pages(folder: &str, pages: &[ListedPage], unlisted: usize) -> Option<String> {
    if pages.is_empty() {
        return None;
    }
    let lines: Vec<String> = pages.iter().map(describe_listed_page).collect();
    let mut list = format!("{OPENING}\n\n{}", lines.join("\n"));
    if unlisted > 0 {
        let more = name_amount(unlisted, "more page is", "more pages are");
        list.push_str(&format!("\n\n{more} in `{folder}`."));
    }

    Some(list)
}

#[cfg(test)]
mod tests {
    use super::describe_code_pages;
    use crate::work::code_pages::listed_page::ListedPage;
    use crate::work::code_pages::page_warning::PageWarning;

    fn page(path: &str, summary: Option<&str>, warnings: Vec<PageWarning>) -> ListedPage {
        ListedPage {
            path: path.to_owned(),
            summary: summary.map(str::to_owned),
            warnings,
        }
    }

    #[test]
    fn lists_each_page_with_its_summary_and_its_warnings() {
        let pages = [
            page("docs/code/api.md", Some("How the api answers."), Vec::new()),
            page(
                "docs/code/list.md",
                Some("How the wish list is kept."),
                vec![PageWarning::Gone(vec!["src/old.rs".to_owned()])],
            ),
            page(
                "docs/code/drawer.md",
                None,
                vec![PageWarning::NoCommit, PageWarning::NoSummary],
            ),
        ];

        assert_eq!(
            describe_code_pages("docs/code", &pages, 0).unwrap(),
            "Each page below describes a part of the code. Open only the pages your task needs, and when a page \
and the code differ, the code is right, so correct the page.\n\n\
- `docs/code/api.md`: How the api answers.\n\
- `docs/code/list.md`: How the wish list is kept. (warning: files it names are gone: `src/old.rs`)\n\
- `docs/code/drawer.md` (warnings: it names no `Checked at` commit; it has no summary line)"
        );
    }

    #[test]
    fn says_how_many_more_pages_the_folder_has() {
        let pages = [page("notes/parts/api.md", Some("How the api answers."), Vec::new())];

        assert!(
            describe_code_pages("notes/parts", &pages, 1)
                .unwrap()
                .ends_with("- `notes/parts/api.md`: How the api answers.\n\n1 more page is in `notes/parts`.")
        );
        assert!(
            describe_code_pages("notes/parts", &pages, 3)
                .unwrap()
                .ends_with("\n\n3 more pages are in `notes/parts`.")
        );
    }

    #[test]
    fn says_nothing_without_pages() {
        assert_eq!(describe_code_pages("docs/code", &[], 0), None);
    }
}
