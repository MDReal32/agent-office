use std::collections::HashMap;

use super::pending_github_sign_in::PendingGithubSignIn;

/// The state's hash of the sign-in that was started first, or None when none is pending.
pub fn find_oldest_sign_in(pending_by_state_hash: &HashMap<String, PendingGithubSignIn>) -> Option<String> {
    pending_by_state_hash
        .iter()
        .min_by_key(|(_, sign_in)| sign_in.expires_at)
        .map(|(state_hash, _)| state_hash.clone())
}
