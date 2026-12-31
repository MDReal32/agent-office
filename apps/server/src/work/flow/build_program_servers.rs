use std::path::Path;

use indexmap::IndexMap;

use super::choose_browser::choose_browser;
use crate::claude::program_server::ProgramServer;
use crate::work::steps::constants::{BROWSER_SERVER, PHONE_SERVER};
use crate::work::tasks::task_phase::TaskPhase;
use crate::workspace::project_config::ProjectConfig;

/// The programs that let an agent work the app: a browser with nobody's sign-ins for the web, a phone
/// for the mobile app.
pub fn build_program_servers(
    config: &ProjectConfig,
    phase: TaskPhase,
    evidence: &Path,
) -> IndexMap<String, ProgramServer> {
    let has_browser = match phase {
        TaskPhase::Build | TaskPhase::Fix | TaskPhase::TestLocally => config.app.is_some(),
        TaskPhase::TestAlpha => true,
        TaskPhase::Learn | TaskPhase::Plan | TaskPhase::Review | TaskPhase::TestMobile => false,
    };
    let mut servers = IndexMap::new();
    if has_browser {
        let own = [
            "--headless".to_owned(),
            "--isolated".to_owned(),
            "--output-dir".to_owned(),
            evidence.to_string_lossy().into_owned(),
        ];
        let browser = choose_browser(&config.browser.args, std::env::consts::OS, Path::exists);
        servers.insert(
            BROWSER_SERVER.to_owned(),
            ProgramServer {
                command: config.browser.command.clone(),
                args: config.browser.args.iter().cloned().chain(browser).chain(own).collect(),
            },
        );
    }
    if phase == TaskPhase::TestMobile
        && let Some(mobile) = &config.mobile
    {
        servers.insert(
            PHONE_SERVER.to_owned(),
            ProgramServer {
                command: mobile.tools.command.clone(),
                args: mobile.tools.args.clone(),
            },
        );
    }

    servers
}
