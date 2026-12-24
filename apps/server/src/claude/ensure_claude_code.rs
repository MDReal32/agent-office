use std::path::{Path, PathBuf};
use std::time::Duration;

use super::claude_code_manifest::ClaudeCodeManifest;
use super::claude_code_platform::claude_code_platform;
use super::claude_download_error::ClaudeDownloadError;
use super::constants::CLAUDE_CODE_VERSION;
use super::find_claude_executable::find_claude_executable;
use super::save_claude_code::save_claude_code;

const STALLED_AFTER: Duration = Duration::from_secs(30);

/// Downloads the Claude Code the office is made for from `releases_url`, unless this machine already
/// has it, and checks it against the release's SHA-256. `on_progress` hears how many bytes have come of
/// how many.
pub async fn ensure_claude_code(
    home: &Path,
    releases_url: &str,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, ClaudeDownloadError> {
    let executable = find_claude_executable(home);
    if executable.is_file() {
        return Ok(executable);
    }
    if let Some(directory) = executable.parent() {
        std::fs::create_dir_all(directory)?;
    }

    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let unknown = || ClaudeDownloadError::UnknownPlatform(format!("{os} {arch}"));
    let platform = claude_code_platform(os, arch, cfg!(target_env = "musl")).ok_or_else(unknown)?;
    let client = reqwest::Client::builder()
        .connect_timeout(STALLED_AFTER)
        .read_timeout(STALLED_AFTER)
        .build()?;
    let release = format!("{releases_url}/{CLAUDE_CODE_VERSION}");
    let get = async |path: String| client.get(path).send().await?.error_for_status();
    let mut manifest: ClaudeCodeManifest = get(format!("{release}/manifest.json")).await?.json().await?;
    let build = manifest.platforms.remove(&platform).ok_or_else(unknown)?;
    let download = get(format!("{release}/{platform}/{}", build.binary)).await?;
    save_claude_code(download, &build, &executable, &mut on_progress).await?;

    Ok(executable)
}
