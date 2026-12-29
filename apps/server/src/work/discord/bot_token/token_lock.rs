use std::fs::{File, TryLockError};
use std::path::PathBuf;

use super::token_files::TokenFiles;
use super::token_holder::TokenHolder;
use crate::launch::remove_if_there::remove_if_there;
use crate::launch::write_private_file::write_private_file;

/// Held by the one running office on this computer that uses a bot token, for as long as its process
/// lives: the system releases it however the process ends. Two offices on one bot would both answer the
/// owner and both keep the server.
#[derive(Debug)]
pub struct TokenLock {
    file: File,
    holder: PathBuf,
}

impl TokenLock {
    /// Takes the token's lock and writes beside it which office holds it, or answers `None` when another
    /// running office holds it already.
    pub fn take(files: &TokenFiles, holder: &TokenHolder) -> std::io::Result<Option<Self>> {
        std::fs::create_dir_all(&files.directory)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&files.lock)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Ok(None),
            Err(TryLockError::Error(error)) => return Err(error),
        }
        remove_if_there(&files.holder)?;
        write_private_file(&files.holder, &serde_json::to_string(holder)?)?;

        Ok(Some(Self {
            file,
            holder: files.holder.clone(),
        }))
    }
}

impl Drop for TokenLock {
    /// Closing the file isn't enough: a program being started at that moment holds a copy of it.
    fn drop(&mut self) {
        if let Err(error) = remove_if_there(&self.holder) {
            tracing::warn!(%error, "couldn't clear which office used the Discord bot");
        }
        if let Err(error) = self.file.unlock() {
            tracing::warn!(%error, "couldn't release the Discord bot's lock");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TokenLock;
    use crate::work::discord::bot_token::token_files::TokenFiles;
    use crate::work::discord::bot_token::token_holder::TokenHolder;

    const TOKEN: &str = "the-secret-bot-token";

    fn holder(name: &str) -> TokenHolder {
        TokenHolder {
            name: name.to_owned(),
            folder: format!("/work/{name}"),
        }
    }

    #[test]
    fn lets_one_office_hold_a_token_and_the_next_one_after_it_was_dropped() {
        let home = tempfile::tempdir().unwrap();
        let files = TokenFiles::of(home.path(), TOKEN);
        let first = TokenLock::take(&files, &holder("shop")).unwrap().unwrap();

        assert!(TokenLock::take(&files, &holder("blog")).unwrap().is_none());
        assert_eq!(TokenHolder::read(&files.holder).unwrap(), Some(holder("shop")));

        drop(first);

        assert_eq!(TokenHolder::read(&files.holder).unwrap(), None);
        let second = TokenLock::take(&files, &holder("blog")).unwrap().unwrap();
        assert_eq!(TokenHolder::read(&files.holder).unwrap(), Some(holder("blog")));
        drop(second);
    }

    #[test]
    fn frees_the_token_even_while_a_copy_of_the_locked_file_is_open() {
        let home = tempfile::tempdir().unwrap();
        let files = TokenFiles::of(home.path(), TOKEN);
        let first = TokenLock::take(&files, &holder("shop")).unwrap().unwrap();
        let _copy = first.file.try_clone().unwrap();

        drop(first);

        assert!(TokenLock::take(&files, &holder("blog")).unwrap().is_some());
    }

    #[test]
    fn replaces_what_an_office_that_crashed_left_beside_the_lock() {
        let home = tempfile::tempdir().unwrap();
        let files = TokenFiles::of(home.path(), TOKEN);
        std::fs::create_dir_all(&files.directory).unwrap();
        std::fs::write(&files.holder, serde_json::to_string(&holder("shop")).unwrap()).unwrap();

        let _lock = TokenLock::take(&files, &holder("blog")).unwrap().unwrap();

        assert_eq!(TokenHolder::read(&files.holder).unwrap(), Some(holder("blog")));
    }

    #[test]
    fn never_blocks_an_office_with_another_token() {
        let home = tempfile::tempdir().unwrap();
        let _first = TokenLock::take(&TokenFiles::of(home.path(), TOKEN), &holder("shop"))
            .unwrap()
            .unwrap();

        let second = TokenLock::take(&TokenFiles::of(home.path(), "another-bot-token"), &holder("blog")).unwrap();

        assert!(second.is_some());
    }

    #[test]
    fn keeps_the_token_out_of_every_file_and_its_name() {
        let home = tempfile::tempdir().unwrap();
        let files = TokenFiles::of(home.path(), TOKEN);

        let _lock = TokenLock::take(&files, &holder("shop")).unwrap().unwrap();

        let mut names: Vec<String> = std::fs::read_dir(&files.directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        let lock = files.lock.file_name().unwrap().to_string_lossy();
        let office = files.holder.file_name().unwrap().to_string_lossy();
        assert_eq!(names, [lock.as_ref(), office.as_ref()]);
        for name in &names {
            assert!(!name.contains(TOKEN));
            let content = std::fs::read(files.directory.join(name)).unwrap();
            assert!(!String::from_utf8_lossy(&content).contains(TOKEN));
        }
    }

    #[cfg(unix)]
    #[test]
    fn writes_which_office_holds_the_token_for_its_owner_alone() {
        use std::os::unix::fs::PermissionsExt;

        let home = tempfile::tempdir().unwrap();
        let files = TokenFiles::of(home.path(), TOKEN);

        let _lock = TokenLock::take(&files, &holder("shop")).unwrap().unwrap();

        let mode = std::fs::metadata(&files.holder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
