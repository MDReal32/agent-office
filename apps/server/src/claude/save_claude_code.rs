use std::path::Path;

use reqwest::Response;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use super::claude_code_manifest::ClaudeCodeBuild;
use super::claude_download_error::ClaudeDownloadError;

/// Writes the download beside `executable` and moves it there only once it is whole and is the
/// released one, so a download cut short never leaves a Claude Code that can't run.
pub async fn save_claude_code(
    mut download: Response,
    build: &ClaudeCodeBuild,
    executable: &Path,
    on_progress: &mut impl FnMut(u64, u64),
) -> Result<(), ClaudeDownloadError> {
    let partial = executable.with_extension(format!("{}.part", uuid::Uuid::new_v4()));
    let written = async {
        let mut file = tokio::fs::File::create(&partial).await?;
        let mut digest = Sha256::new();
        let mut received = 0;
        while let Some(chunk) = download.chunk().await? {
            file.write_all(&chunk).await?;
            digest.update(&chunk);
            received += chunk.len() as u64;
            on_progress(received, build.size);
        }
        file.sync_all().await?;
        let found = hex::encode(digest.finalize());
        if !found.eq_ignore_ascii_case(&build.checksum) {
            return Err(ClaudeDownloadError::WrongChecksum {
                expected: build.checksum.clone(),
                found,
            });
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&partial, std::fs::Permissions::from_mode(0o755))?;
        }
        Ok(std::fs::rename(&partial, executable)?)
    }
    .await;
    if written.is_err() {
        std::fs::remove_file(&partial).ok();
    }

    written
}
