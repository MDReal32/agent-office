use serde::Serialize;

/// What a sign-in answers, `OfficeSession` in `@agent-office/api`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfficeSession {
    pub access_token: String,
    pub expires_in: i64,
    pub superadmin: bool,
}
