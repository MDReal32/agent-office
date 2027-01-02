use std::path::Path;

/// The name of a step's folder, or of the one whose work the shared folder holds now.
pub fn find_place(folder: &Path) -> String {
    let name = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
    if name != "shared" {
        return name;
    }

    std::fs::read_to_string(folder.with_file_name("shared.holder")).unwrap_or(name)
}
