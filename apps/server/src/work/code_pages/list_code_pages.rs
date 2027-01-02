use std::path::Path;

use super::describe_code_pages::describe_code_pages;
use super::find_page_warnings::find_page_warnings;
use super::listed_page::ListedPage;
use super::page_reading::PageReading;
use super::page_warning::PageWarning;
use super::read_code_pages::read_code_pages;
use crate::work::repository::project_repository::ProjectRepository;

/// How many pages a brief lists at most, so that a big folder doesn't fill it.
pub const LISTED_PAGES: usize = 60;

/// The list of the project's pages of the code in the step's clone, with their warnings, for the brief of a
/// step. Nothing when the clone has no pages. A page without a summary shows its title in its place.
pub async fn list_code_pages(repository: &ProjectRepository, clone: &Path) -> Option<String> {
    let folder = repository.config.code_pages.as_str();
    let readings = read_code_pages(clone, folder);
    let mut listed = Vec::new();
    for reading in readings.iter().take(LISTED_PAGES) {
        listed.push(match reading {
            PageReading::Read(page) => ListedPage {
                path: page.path.clone(),
                summary: page.summary.clone().or_else(|| page.title.clone()),
                warnings: find_page_warnings(repository, clone, page).await,
            },
            PageReading::Unreadable { path, reason } => ListedPage {
                path: path.clone(),
                summary: None,
                warnings: vec![PageWarning::Unreadable(reason.clone())],
            },
        });
    }

    describe_code_pages(folder, &listed, readings.len() - listed.len())
}

#[cfg(test)]
mod tests {
    use super::list_code_pages;
    use crate::work::code_pages::test_project::TestProject;

    #[tokio::test]
    async fn lists_sixty_pages_and_says_how_many_more_there_are() {
        let project = TestProject::start().await;
        project.write("src/part.rs", "one\n");
        let checked = project.commit("add the part").await;
        let long_summary = "word ".repeat(50);
        for number in 0..62 {
            let summary = if number == 0 { long_summary.as_str() } else { "A part." };
            project.write(
                &format!("docs/code/part-{number:02}.md"),
                &format!("# Part {number}\n\n{summary}\n\nChecked at: {checked}\nCovers: src/part.rs\n"),
            );
        }

        let list = list_code_pages(&project.repository, project.path()).await.unwrap();

        let lines: Vec<&str> = list.lines().filter(|line| line.starts_with("- ")).collect();
        assert_eq!(lines.len(), 60);
        assert_eq!(lines[59], "- `docs/code/part-59.md`: A part.");
        let first = lines[0].strip_prefix("- `docs/code/part-00.md`: ").unwrap();
        assert_eq!(first.chars().count(), 200);
        assert!(first.ends_with('…'));
        assert!(list.ends_with("\n\n2 more pages are in `docs/code`."));
    }

    #[tokio::test]
    async fn warns_of_a_page_that_can_not_be_read_and_shows_a_title_for_a_missing_summary() {
        let project = TestProject::start().await;
        project.write("src/part.rs", "one\n");
        let checked = project.commit("add the part").await;
        project.write(
            "docs/code/part.md",
            &format!("# The part\n\nChecked at: {checked}\nCovers: src/part.rs\n"),
        );
        std::fs::write(project.path().join("docs/code/broken.md"), [0xff, 0xfe]).unwrap();

        let list = list_code_pages(&project.repository, project.path()).await.unwrap();

        let lines: Vec<&str> = list.lines().filter(|line| line.starts_with("- ")).collect();
        assert_eq!(lines.len(), 2);
        assert!(
            lines[0].starts_with("- `docs/code/broken.md` (warning: it can't be read: "),
            "{}",
            lines[0]
        );
        assert_eq!(
            lines[1],
            "- `docs/code/part.md`: The part (warning: it has no summary line)"
        );
    }

    #[tokio::test]
    async fn lists_nothing_without_pages() {
        let project = TestProject::start().await;

        assert_eq!(list_code_pages(&project.repository, project.path()).await, None);
        std::fs::create_dir_all(project.path().join("docs/code")).unwrap();
        assert_eq!(list_code_pages(&project.repository, project.path()).await, None);
    }
}
