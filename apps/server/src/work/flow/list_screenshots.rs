use std::path::{Path, PathBuf};

const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webm"];

/// The pictures a tester took, in the order of their names.
pub fn list_screenshots(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut pictures: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| PICTURES.contains(&extension.to_ascii_lowercase().as_str()))
        })
        .collect();
    pictures.sort();

    pictures
}
