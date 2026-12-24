use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use agent_office::claude::claude_code_platform::claude_code_platform;
use agent_office::claude::claude_download_error::ClaudeDownloadError;
use agent_office::claude::constants::CLAUDE_CODE_VERSION;
use agent_office::claude::ensure_claude_code::ensure_claude_code;
use agent_office::claude::find_claude_executable::find_claude_executable;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;

const RELEASED: &[u8] = b"#!/bin/sh\necho released\n";

struct Releases {
    url: String,
    requests: Arc<AtomicUsize>,
}

async fn serve_release(checksum: String) -> Releases {
    let requests = Arc::new(AtomicUsize::new(0));
    let platform =
        claude_code_platform(std::env::consts::OS, std::env::consts::ARCH, cfg!(target_env = "musl")).unwrap();
    let manifest = json!({
        "version": CLAUDE_CODE_VERSION,
        "platforms": { &platform: { "binary": "claude", "checksum": checksum, "size": RELEASED.len() } }
    });
    let (for_manifest, for_binary) = (requests.clone(), requests.clone());
    let router = Router::new()
        .route(
            &format!("/{CLAUDE_CODE_VERSION}/manifest.json"),
            get(|| async move {
                for_manifest.fetch_add(1, Ordering::SeqCst);
                Json(manifest)
            }),
        )
        .route(
            &format!("/{CLAUDE_CODE_VERSION}/{platform}/claude"),
            get(|| async move {
                for_binary.fetch_add(1, Ordering::SeqCst);
                RELEASED
            }),
        );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await });

    Releases { url, requests }
}

fn files_beside(executable: &Path) -> usize {
    std::fs::read_dir(executable.parent().unwrap()).unwrap().count()
}

#[tokio::test]
async fn downloads_the_release_once_and_makes_it_runnable() {
    let home = tempfile::tempdir().unwrap();
    let releases = serve_release(hex::encode(Sha256::digest(RELEASED))).await;
    let mut progress = Vec::new();

    let executable = ensure_claude_code(home.path(), &releases.url, |received, size| {
        progress.push((received, size))
    })
    .await
    .unwrap();
    ensure_claude_code(home.path(), &releases.url, |_, _| {}).await.unwrap();

    assert_eq!(std::fs::read(&executable).unwrap(), RELEASED);
    assert_eq!(files_beside(&executable), 1);
    assert_eq!(releases.requests.load(Ordering::SeqCst), 2);
    let size = RELEASED.len() as u64;
    assert_eq!(progress.last(), Some(&(size, size)));
    #[cfg(unix)]
    assert!(std::process::Command::new(&executable).status().unwrap().success());
}

#[tokio::test]
async fn refuses_a_download_that_is_not_the_released_one_and_keeps_nothing_of_it() {
    let home = tempfile::tempdir().unwrap();
    let releases = serve_release("00".repeat(32)).await;

    let error = ensure_claude_code(home.path(), &releases.url, |_, _| {})
        .await
        .unwrap_err();

    assert!(matches!(error, ClaudeDownloadError::WrongChecksum { .. }), "{error}");
    let executable = find_claude_executable(home.path());
    assert!(!executable.exists());
    assert_eq!(files_beside(&executable), 0);
}
