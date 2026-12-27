use std::path::Path;

use url::Url;

use super::project_remote::ProjectRemote;
use super::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;
use crate::work::repository::constants::REMOTE;

/// Where a repository is cloned from, as its settings say it, or `None` without a remote. The home
/// commits the address, so a name and password in it are left out.
pub async fn find_remote(programs: &ProgramRunner, repository: &Path) -> Result<Option<ProjectRemote>, ProgramError> {
    let remotes = run_git(programs, &["remote"], repository).await?;
    let Some(remote) = remotes
        .lines()
        .find(|&remote| remote == REMOTE)
        .or_else(|| remotes.lines().next())
    else {
        return Ok(None);
    };
    let setting = format!("remote.{remote}.url");
    let url = run_git(programs, &["config", "--get", &setting], repository).await;

    Ok(url.ok().map(|url| ProjectRemote {
        name: remote.to_owned(),
        url: without_credentials(&url),
    }))
}

fn without_credentials(url: &str) -> String {
    let Ok(mut parsed) = Url::parse(url) else {
        return url.to_owned();
    };
    let has_credentials = !parsed.username().is_empty() || parsed.password().is_some();
    if !has_credentials || !matches!(parsed.scheme(), "http" | "https") {
        return url.to_owned();
    }
    let is_stripped = parsed.set_username("").is_ok() && parsed.set_password(None).is_ok();

    if is_stripped { parsed.into() } else { url.to_owned() }
}

#[cfg(test)]
mod tests {
    use super::without_credentials;

    #[test]
    fn leaves_a_token_out_and_any_other_address_as_it_is() {
        for (url, expected) in [
            (
                "https://me:token@git.example.com/o/shop.git",
                "https://git.example.com/o/shop.git",
            ),
            (
                "https://token@git.example.com/o/shop.git",
                "https://git.example.com/o/shop.git",
            ),
            ("https://git.example.com/o/shop", "https://git.example.com/o/shop"),
            ("git@git.example.com:o/shop.git", "git@git.example.com:o/shop.git"),
            (
                "ssh://git@git.example.com/o/shop.git",
                "ssh://git@git.example.com/o/shop.git",
            ),
            ("/srv/git/shop.git", "/srv/git/shop.git"),
        ] {
            assert_eq!(without_credentials(url), expected);
        }
    }
}
