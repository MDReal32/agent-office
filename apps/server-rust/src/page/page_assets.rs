use rust_embed::RustEmbed;

/// The page's build, `apps/client/build`. A release build carries it inside the executable; a debug
/// build reads it from the folder, as it is when the build runs.
#[derive(RustEmbed)]
#[folder = "../client/build/"]
#[allow_missing = true]
pub struct PageAssets;
