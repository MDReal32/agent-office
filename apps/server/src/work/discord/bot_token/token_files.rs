use std::path::{Path, PathBuf};

use super::constants::{HOLDER_EXTENSION, LOCK_EXTENSION, TOKEN_LOCKS_DIRECTORY};
use crate::auth::hash_secret::hash_secret;
use crate::constants::OFFICE_HOME_DIRECTORY;

/// Where the offices on this computer agree on one bot token, named by its SHA-256 so that no file
/// holds the token or its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenFiles {
    pub directory: PathBuf,
    pub lock: PathBuf,
    /// Which office holds the lock, for another one to name.
    pub holder: PathBuf,
}

impl TokenFiles {
    pub fn of(home: &Path, token: &str) -> Self {
        let directory = home.join(OFFICE_HOME_DIRECTORY).join(TOKEN_LOCKS_DIRECTORY);
        let name = hash_secret(token);

        Self {
            lock: directory.join(format!("{name}.{LOCK_EXTENSION}")),
            holder: directory.join(format!("{name}.{HOLDER_EXTENSION}")),
            directory,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::TokenFiles;
    use crate::auth::hash_secret::hash_secret;

    #[test]
    fn names_the_files_of_a_token_by_its_hash_alone() {
        let files = TokenFiles::of(Path::new("/home/someone"), "secret-token");
        let directory = Path::new("/home/someone/.agent-office/discord");
        let hash = hash_secret("secret-token");

        assert_eq!(files.directory, directory);
        assert_eq!(files.lock, directory.join(format!("{hash}.lock")));
        assert_eq!(files.holder, directory.join(format!("{hash}.office")));
        assert_ne!(files, TokenFiles::of(Path::new("/home/someone"), "other-token"));
    }
}
