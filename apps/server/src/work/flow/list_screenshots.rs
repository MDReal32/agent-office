use std::collections::HashSet;
use std::path::{Path, PathBuf};

const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webm"];

/// The pictures a tester took, in the order of their names. One that a second try took again is left out.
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
    let mut seen = HashSet::new();
    pictures.retain(|picture| std::fs::read(picture).map_or(true, |bytes| seen.insert(bytes)));

    pictures
}

#[cfg(test)]
mod tests {
    use super::list_screenshots;

    #[test]
    fn lists_each_picture_once_and_nothing_else() {
        let folder = tempfile::tempdir().unwrap();
        for (name, bytes) in [("2.png", "b"), ("1.png", "a"), ("3.png", "a"), ("notes.txt", "c")] {
            std::fs::write(folder.path().join(name), bytes).unwrap();
        }

        let names: Vec<_> = list_screenshots(folder.path())
            .into_iter()
            .map(|picture| picture.file_name().unwrap().to_owned())
            .collect();

        assert_eq!(names, ["1.png", "2.png"]);
    }
}
