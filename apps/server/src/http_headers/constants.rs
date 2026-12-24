pub const REQUEST_ID_HEADER: &str = "x-request-id";

pub const RESPONSE_TIME_HEADER: &str = "x-response-time";

/// The page may load and send only to the office itself, so nothing an agent writes in the chat can make
/// it call another address.
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
     img-src 'self' blob: data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// Transport and isolation policies (HSTS, COOP, COEP, CORP) are left out, since the office answers
/// plain HTTP on this machine only.
pub const SECURITY_HEADERS: [(&str, &str); 6] = [
    ("content-security-policy", CONTENT_SECURITY_POLICY),
    ("x-content-type-options", "nosniff"),
    ("x-dns-prefetch-control", "off"),
    ("x-frame-options", "DENY"),
    ("x-permitted-cross-domain-policies", "none"),
    ("x-xss-protection", "0"),
];
