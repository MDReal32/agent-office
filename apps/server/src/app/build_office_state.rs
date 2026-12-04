use std::sync::Arc;

use super::office_state::OfficeState;
use super::office_state_sources::OfficeStateSources;
use crate::auth::access_tokens_service::AccessTokensService;
use crate::auth::auth_service::AuthService;
use crate::auth::github_sign_ins_service::GithubSignInsService;
use crate::auth::superadmin_service::SuperadminService;
use crate::github::find_github_app::find_github_app;

/// The services over what the office read at start, wired together as Nest's modules wired them.
pub fn build_office_state(sources: OfficeStateSources) -> OfficeState {
    let access_tokens = Arc::new(AccessTokensService::new(sources.database.clone()));
    let superadmin = Arc::new(SuperadminService::new(sources.database.clone()));
    let auth = Arc::new(AuthService {
        access_tokens: access_tokens.clone(),
        github_sign_ins: Arc::new(GithubSignInsService::default()),
        github: Arc::new(sources.github),
        superadmin: superadmin.clone(),
        github_app: find_github_app(sources.config.sign_in.github_org.as_deref(), &sources.settings),
    });

    OfficeState {
        workspace_root: Arc::new(sources.workspace_root),
        config: Arc::new(sources.config),
        settings: Arc::new(sources.settings),
        database: sources.database,
        access_tokens,
        superadmin,
        auth,
    }
}
