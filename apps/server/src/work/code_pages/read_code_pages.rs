use std::io::ErrorKind;
use std::path::Path;

use super::code_page::CodePage;
use super::page_path::page_path;
use super::page_reading::PageReading;

const PAGE_ENDING: &str = ".md";

/// Reads the `*.md` files right in `folder` of the clone, sorted by their path. A folder that isn't there
/// holds no pages, and one that can't be listed is logged and holds none.
pub fn read_code_pages(clone: &Path, folder: &str) -> Vec<PageReading> {
    let entries = match std::fs::read_dir(clone.join(folder)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            tracing::warn!(%error, folder, "the folder of the pages of the code can't be listed");
            return Vec::new();
        }
    };
    let mut pages: Vec<(String, std::path::PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_owned();
            name.ends_with(PAGE_ENDING)
                .then(|| (page_path(folder, &name), entry.path()))
        })
        .collect();
    pages.sort();

    pages
        .into_iter()
        .map(|(path, file)| match std::fs::read_to_string(file) {
            Ok(text) => PageReading::Read(CodePage::parse(&path, &text)),
            Err(error) => PageReading::Unreadable {
                path,
                reason: error.to_string(),
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::read_code_pages;
    use crate::work::code_pages::page_reading::PageReading;

    fn path_of(reading: &PageReading) -> &str {
        match reading {
            PageReading::Read(page) => &page.path,
            PageReading::Unreadable { path, .. } => path,
        }
    }

    #[test]
    fn reads_the_pages_right_in_the_folder_sorted_by_path() {
        let clone = tempfile::tempdir().unwrap();
        let folder = clone.path().join("docs/code");
        std::fs::create_dir_all(folder.join("old.md")).unwrap();
        std::fs::create_dir_all(folder.join("parts")).unwrap();
        std::fs::write(folder.join("work.md"), "# Work\n\nHow work is done.\n").unwrap();
        std::fs::write(folder.join("api.md"), "# Api\n\nHow the api answers.\n").unwrap();
        std::fs::write(folder.join("notes.txt"), "# Notes\n").unwrap();
        std::fs::write(folder.join("parts/inner.md"), "# Inner\n").unwrap();
        std::fs::write(folder.join("broken.md"), [0xff, 0xfe]).unwrap();

        let readings = read_code_pages(clone.path(), "./docs/code/");

        assert_eq!(
            readings.iter().map(path_of).collect::<Vec<_>>(),
            ["docs/code/api.md", "docs/code/broken.md", "docs/code/work.md"]
        );
        let PageReading::Read(api) = &readings[0] else {
            panic!("the page can be read: {:?}", readings[0]);
        };
        assert_eq!(api.summary.as_deref(), Some("How the api answers."));
        assert!(matches!(&readings[1], PageReading::Unreadable { reason, .. } if !reason.is_empty()));
    }

    #[test]
    fn finds_no_pages_in_a_folder_that_is_not_there() {
        let clone = tempfile::tempdir().unwrap();

        assert_eq!(read_code_pages(clone.path(), "docs/code"), []);
    }
}
