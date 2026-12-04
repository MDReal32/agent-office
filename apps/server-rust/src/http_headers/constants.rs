pub const REQUEST_ID_HEADER: &str = "x-request-id";

pub const RESPONSE_TIME_HEADER: &str = "x-response-time";

/// Only the `X-*` security headers. Transport and isolation policies (CSP, HSTS, COOP, COEP, CORP)
/// belong to whatever serves the page and terminates TLS rather than to the API.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    ("x-content-type-options", "nosniff"),
    ("x-dns-prefetch-control", "off"),
    ("x-frame-options", "DENY"),
    ("x-permitted-cross-domain-policies", "none"),
    ("x-xss-protection", "0"),
];
