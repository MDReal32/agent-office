use std::path::{Component, Path, PathBuf};

use super::page_assets::PageAssets;
use super::page_file::PageFile;

/// Where the page's files come from: the build inside the executable, or a folder, which the tests
/// give.
#[derive(Debug, Clone)]
pub enum PageSource {
    Embedded,
    Directory(PathBuf),
}

impl PageSource {
    /// The file at `path`, relative to the page's root, or None for a path that names none or leads
    /// out of it.
    pub fn read(&self, path: &str) -> Option<PageFile> {
        let relative = Path::new(path.trim_start_matches('/'));
        if relative
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
        {
            return None;
        }
        let media_type = mime_guess::from_path(relative).first_or_octet_stream().to_string();

        match self {
            PageSource::Embedded => {
                let file = PageAssets::get(relative.to_str()?)?;
                Some(PageFile {
                    bytes: file.data,
                    media_type,
                })
            }
            PageSource::Directory(root) => {
                let file = root.join(relative);
                if !file.is_file() {
                    return None;
                }
                let bytes = std::fs::read(file).ok()?;
                Some(PageFile {
                    bytes: bytes.into(),
                    media_type,
                })
            }
        }
    }
}
