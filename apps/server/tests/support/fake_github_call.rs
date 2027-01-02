/// A request the office made to the fake GitHub.
#[derive(Debug, Clone)]
pub struct FakeGithubCall {
    pub path: String,
    pub body: Option<serde_json::Value>,
}
