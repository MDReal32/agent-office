use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use super::constants::{GITHUB_SIGN_IN_SECRET_BYTES, GITHUB_SIGN_IN_TTL_MS, MAX_PENDING_GITHUB_SIGN_INS};
use super::find_oldest_sign_in::find_oldest_sign_in;
use super::generate_secret::generate_secret;
use super::hash_secret::hash_secret;
use super::now_millis::now_millis;
use super::pending_github_sign_in::PendingGithubSignIn;

/// Remembers each started GitHub sign-in's code verifier under its state's hash until GitHub sends
/// the browser back. A state works once and for ten minutes. Anyone on this machine may start one, so
/// only so many are remembered.
#[derive(Debug, Default)]
pub struct GithubSignInsService {
    pending_by_state_hash: Mutex<HashMap<String, PendingGithubSignIn>>,
}

impl GithubSignInsService {
    /// Starts a sign-in, and answers its state and code verifier.
    pub fn open(&self) -> Result<(String, String), getrandom::Error> {
        let state = generate_secret(GITHUB_SIGN_IN_SECRET_BYTES)?;
        let code_verifier = generate_secret(GITHUB_SIGN_IN_SECRET_BYTES)?;
        let now = now_millis();
        let mut pending = self
            .pending_by_state_hash
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        pending.retain(|_, sign_in| sign_in.expires_at > now);
        if pending.len() >= MAX_PENDING_GITHUB_SIGN_INS
            && let Some(oldest) = find_oldest_sign_in(&pending)
        {
            pending.remove(&oldest);
        }
        pending.insert(
            hash_secret(&state),
            PendingGithubSignIn {
                code_verifier: code_verifier.clone(),
                expires_at: now + GITHUB_SIGN_IN_TTL_MS,
            },
        );

        Ok((state, code_verifier))
    }

    /// The code verifier of the sign-in `state` started, once, or None for a state that expired, was
    /// used or was never handed out.
    pub fn consume(&self, state: &str) -> Option<String> {
        let mut pending = self
            .pending_by_state_hash
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let sign_in = pending.remove(&hash_secret(state))?;

        (sign_in.expires_at > now_millis()).then_some(sign_in.code_verifier)
    }
}

#[cfg(test)]
mod tests {
    use super::GithubSignInsService;
    use crate::auth::constants::MAX_PENDING_GITHUB_SIGN_INS;

    #[test]
    fn hands_back_a_state_verifier_once() {
        let sign_ins = GithubSignInsService::default();
        let (state, code_verifier) = sign_ins.open().unwrap();

        assert_eq!(sign_ins.consume(&state), Some(code_verifier));
        assert_eq!(sign_ins.consume(&state), None);
        assert_eq!(sign_ins.consume("made-up-state"), None);
    }

    #[test]
    fn remembers_only_so_many_started_sign_ins() {
        let sign_ins = GithubSignInsService::default();
        for _ in 0..MAX_PENDING_GITHUB_SIGN_INS * 2 {
            sign_ins.open().unwrap();
        }
        let (state, code_verifier) = sign_ins.open().unwrap();

        assert_eq!(
            sign_ins.pending_by_state_hash.lock().unwrap().len(),
            MAX_PENDING_GITHUB_SIGN_INS
        );
        assert_eq!(sign_ins.consume(&state), Some(code_verifier));
    }
}
