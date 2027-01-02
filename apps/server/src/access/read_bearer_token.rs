use super::constants::BEARER_SCHEME;

/// The token of an `Authorization: Bearer <token>` header, the scheme in any case, or None.
pub fn read_bearer_token(authorization: Option<&str>) -> Option<&str> {
    let (scheme, rest) = authorization?.split_at_checked(BEARER_SCHEME.len())?;
    if !scheme.eq_ignore_ascii_case(BEARER_SCHEME) || !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let token = rest.trim_start();

    (!token.is_empty() && !token.contains(char::is_whitespace)).then_some(token)
}

#[cfg(test)]
mod tests {
    use super::read_bearer_token;

    #[test]
    fn reads_the_token_of_a_bearer_header_only() {
        assert_eq!(read_bearer_token(Some("Bearer abc")), Some("abc"));
        assert_eq!(read_bearer_token(Some("bearer   abc")), Some("abc"));
        assert_eq!(read_bearer_token(Some("Bearerabc")), None);
        assert_eq!(read_bearer_token(Some("Bearer ")), None);
        assert_eq!(read_bearer_token(Some("Bearer a b")), None);
        assert_eq!(read_bearer_token(Some("Basic abc")), None);
        assert_eq!(read_bearer_token(None), None);
    }
}
