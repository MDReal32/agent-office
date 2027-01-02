use std::path::{Component, Path};

/// The path of a page in the folder, written as git writes paths: its parts with `/` between them, `.` left
/// out and `..` taking back the part before it.
pub fn page_path(folder: &str, name: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    for component in Path::new(folder).join(name).components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::ParentDir => {
                parts.pop();
            }
            Component::CurDir | Component::RootDir | Component::Prefix(_) => {}
        }
    }

    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::page_path;

    #[test]
    fn writes_the_path_as_git_does() {
        for folder in [
            "docs/code",
            "docs/code/",
            "./docs/code",
            "docs/./code",
            "notes/../docs/code",
        ] {
            assert_eq!(page_path(folder, "work.md"), "docs/code/work.md", "{folder}");
        }
    }
}
