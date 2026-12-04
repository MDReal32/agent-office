use std::path::Path;

/// Lets only the file's owner read and write it. Windows keeps a user's files private through their
/// profile's permissions instead.
#[cfg(unix)]
pub fn restrict_file_to_owner(file: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
pub fn restrict_file_to_owner(_file: &Path) -> std::io::Result<()> {
    Ok(())
}
