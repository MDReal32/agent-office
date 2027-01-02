use sha2::{Digest, Sha256};

/// A secret's SHA-256 in hex, which is all the office keeps of a token or a state.
pub fn hash_secret(secret: &str) -> String {
    hex::encode(Sha256::digest(secret.as_bytes()))
}
