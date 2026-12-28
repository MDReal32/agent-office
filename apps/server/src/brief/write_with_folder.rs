use std::path::Path;

/// Writes a file whose folder may not be there yet, as in an office home that has had no brief.
pub fn write_with_folder(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }

    std::fs::write(file, text)
}
