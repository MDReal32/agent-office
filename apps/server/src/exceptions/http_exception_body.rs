use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HttpExceptionBody<'a> {
    pub message: &'a str,
    pub error: &'a str,
    pub status_code: u16,
}
