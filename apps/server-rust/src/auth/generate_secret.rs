use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

/// A random secret of `bytes` bytes from the system's generator, in base64url.
pub fn generate_secret(bytes: usize) -> Result<String, getrandom::Error> {
    let mut secret = vec![0u8; bytes];
    getrandom::fill(&mut secret)?;

    Ok(URL_SAFE_NO_PAD.encode(secret))
}
