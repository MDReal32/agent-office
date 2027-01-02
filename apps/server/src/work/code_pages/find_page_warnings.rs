use std::path::Path;

use super::code_page::CodePage;
use super::find_commit_warning::find_commit_warning;
use super::find_gone_files::find_gone_files;
use super::page_warning::PageWarning;
use crate::work::repository::project_repository::ProjectRepository;

/// Everything that is wrong with a page in the clone: what its commit says against it, the files it names
/// that are gone, and a missing summary.
pub async fn find_page_warnings(repository: &ProjectRepository, clone: &Path, page: &CodePage) -> Vec<PageWarning> {
    let gone = find_gone_files(clone, &page.named_files);
    let warnings = [
        find_commit_warning(repository, clone, page).await,
        (!gone.is_empty()).then_some(PageWarning::Gone(gone)),
        page.summary.is_none().then_some(PageWarning::NoSummary),
    ];

    warnings.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::find_page_warnings;
    use crate::work::code_pages::code_page::CodePage;
    use crate::work::code_pages::page_warning::PageWarning;
    use crate::work::code_pages::test_project::TestProject;

    const PAGE: &str = "docs/code/list.md";

    fn page_text(commit: &str) -> String {
        format!(
            "# The list\n\nHow the wish list is kept.\n\nChecked at: {commit}\nCovers: src/list\n\n## Main files and types\n\n`src/list/keep.rs` keeps it, and `src/shared/names.rs` names it. It is merged into `agent-office/integration`.\n"
        )
    }

    async fn project_with_page() -> (TestProject, String) {
        let project = TestProject::start().await;
        project.write("src/list/keep.rs", "one\n");
        project.write("src/list/show.rs", "one\n");
        project.write("src/shared/names.rs", "one\n");
        project.write("src/other.rs", "one\n");
        let checked = project.commit("add the list").await;
        project.write(PAGE, &page_text(&checked));
        project.commit("describe the list").await;

        (project, checked)
    }

    async fn warnings_of(project: &TestProject) -> Vec<PageWarning> {
        let page = CodePage::parse(PAGE, &project.read(PAGE));

        find_page_warnings(&project.repository, project.path(), &page).await
    }

    #[tokio::test]
    async fn finds_nothing_wrong_with_a_whole_page_that_is_up_to_date() {
        let (project, _) = project_with_page().await;
        project.write("src/other.rs", "two\n");
        project.commit("change what the page doesn't cover").await;

        assert_eq!(warnings_of(&project).await, []);
    }

    #[tokio::test]
    async fn warns_of_a_page_without_a_commit() {
        let (project, _) = project_with_page().await;
        project.write(PAGE, &page_text("").replace("Checked at: \n", ""));

        assert_eq!(warnings_of(&project).await, [PageWarning::NoCommit]);
    }

    #[tokio::test]
    async fn warns_of_a_page_without_a_summary() {
        let (project, checked) = project_with_page().await;
        project.write(PAGE, &page_text(&checked).replace("How the wish list is kept.\n", ""));

        assert_eq!(warnings_of(&project).await, [PageWarning::NoSummary]);
    }

    #[tokio::test]
    async fn names_a_covered_file_a_later_commit_changed_without_the_page() {
        let (project, _) = project_with_page().await;
        project.write("src/list/show.rs", "two\n");
        project.write("src/other.rs", "two\n");
        project.commit("show the list another way").await;

        assert_eq!(
            warnings_of(&project).await,
            [PageWarning::Changed(vec!["src/list/show.rs".to_owned()])]
        );
    }

    #[tokio::test]
    async fn finds_no_changed_files_for_a_page_that_covers_nothing() {
        let (project, checked) = project_with_page().await;
        project.write(PAGE, &page_text(&checked).replace("Covers: src/list\n", ""));
        project.commit("cover nothing").await;
        project.write("src/list/show.rs", "two\n");
        project.commit("show the list another way").await;

        assert_eq!(warnings_of(&project).await, []);
    }

    #[tokio::test]
    async fn leaves_alone_a_commit_that_changed_the_page_with_its_part() {
        let (project, checked) = project_with_page().await;
        project.write("src/list/show.rs", "two\n");
        project.write(PAGE, &page_text(&checked).replace("is kept.", "is kept and shown."));
        project.commit("show the list another way and say so").await;

        assert_eq!(warnings_of(&project).await, []);
    }

    #[tokio::test]
    async fn leaves_alone_a_merge_commit_that_brings_in_a_covered_change() {
        let project = TestProject::start().await;
        project.write("src/list/keep.rs", "one\n");
        project.write("src/list/show.rs", "one\n");
        project.write("src/shared/names.rs", "one\n");
        project.commit("add the list").await;
        project.git(&["checkout", "--quiet", "-b", "side"]).await;
        project.write("src/list/show.rs", "two\n");
        let checked = project.commit("show the list another way").await;
        project.git(&["checkout", "--quiet", "main"]).await;
        project.write(PAGE, &page_text(&checked));
        project.commit("describe the list").await;
        project
            .git(&["merge", "--quiet", "--no-ff", "-m", "bring in the side", "side"])
            .await;

        assert_eq!(project.git(&["log", "-1", "--format=%p"]).await.split(' ').count(), 2);
        assert_eq!(warnings_of(&project).await, []);
    }

    #[tokio::test]
    async fn names_a_file_the_page_names_that_was_deleted() {
        let (project, _) = project_with_page().await;
        project.remove("src/shared/names.rs");
        project.write("src/shared/other.rs", "one\n");
        project.commit("drop the names").await;

        assert_eq!(
            warnings_of(&project).await,
            [PageWarning::Gone(vec!["src/shared/names.rs".to_owned()])]
        );
    }

    #[tokio::test]
    async fn warns_of_a_commit_the_history_does_not_have() {
        let (project, _) = project_with_page().await;
        for commit in ["deadbeefdeadbeef", "yesterday"] {
            project.write(PAGE, &page_text(commit));

            assert_eq!(
                warnings_of(&project).await,
                [PageWarning::UnknownCommit(commit.to_owned())],
                "{commit}"
            );
        }
    }

    #[tokio::test]
    async fn warns_of_a_commit_that_is_on_another_branch_only() {
        let project = TestProject::start().await;
        project.write("src/list/keep.rs", "one\n");
        project.write("src/shared/names.rs", "one\n");
        project.commit("add the list").await;
        project.git(&["checkout", "--quiet", "-b", "side"]).await;
        project.write("src/list/keep.rs", "two\n");
        let elsewhere = project.commit("keep the list another way").await;
        project.git(&["checkout", "--quiet", "main"]).await;
        project.write(PAGE, &page_text(&elsewhere));

        assert_eq!(
            warnings_of(&project).await,
            [PageWarning::UnknownCommit(elsewhere.clone())]
        );
    }
}
