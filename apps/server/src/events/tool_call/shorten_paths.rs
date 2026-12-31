use std::path::Path;

/// The text with paths told from where the agent works, and those in the person's home from `~`.
pub fn shorten_paths(text: &str, root: Option<&Path>) -> String {
    let told = match root {
        Some(root) => replace_folder(text, root, ""),
        None => text.to_owned(),
    };

    match std::env::home_dir() {
        Some(home) => replace_folder(&told, &home, "~/"),
        None => told,
    }
}

/// Puts `start` before what lies in `folder`, and leaves folders alone whose names only begin the same.
fn replace_folder(text: &str, folder: &Path, start: &str) -> String {
    let folder = folder.display().to_string();
    if folder.len() < 2 {
        return text.to_owned();
    }
    let itself = if start.is_empty() {
        "."
    } else {
        start.trim_end_matches('/')
    };
    let mut parts = text.split(folder.as_str());
    let mut told = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        if let Some(inside) = part.strip_prefix('/') {
            told.push_str(start);
            told.push_str(inside);
        } else if part.starts_with(|letter: char| letter.is_alphanumeric() || "-_.".contains(letter)) {
            told.push_str(&folder);
            told.push_str(part);
        } else {
            told.push_str(itself);
            told.push_str(part);
        }
    }

    told
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::replace_folder;

    #[test]
    fn tells_paths_from_a_folder_and_leaves_its_neighbours() {
        let folder = Path::new("/work/shop");

        assert_eq!(
            replace_folder("ls /work/shop /work/shop/src /work/shop-old/src", folder, ""),
            "ls . src /work/shop-old/src"
        );
        assert_eq!(replace_folder("/work/shop/src", folder, "~/"), "~/src");
    }
}
