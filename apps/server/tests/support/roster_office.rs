use axum::http::{Method, StatusCode};
use serde_json::Value;

use super::agents::without_id;
use super::constants::{API, OFFICE_CONFIG_FILE};
use super::copy_test_workspace::copy_test_workspace;
use super::fake_github::FakeGithub;
use super::test_office::TestOffice;

/// The office over a copy of the test workspace, with its superadmin and a member signed in.
pub struct RosterOffice {
    pub office: TestOffice,
    pub workspace: tempfile::TempDir,
    pub superadmin: String,
    pub member: String,
    _github: FakeGithub,
}

impl RosterOffice {
    pub async fn start() -> Self {
        let workspace = copy_test_workspace();
        let config_file = workspace.path().join(OFFICE_CONFIG_FILE);
        let config = std::fs::read_to_string(&config_file).unwrap();
        std::fs::write(&config_file, format!("# The test workspace's office.\n{config}")).unwrap();
        let github = FakeGithub::start().await;
        let office = TestOffice::start_in_workspace(workspace.path(), github.endpoints());
        let superadmin = bearer(&office.sign_in("member-code").await);
        let member = bearer(&office.sign_in("second-member-code").await);

        Self {
            office,
            workspace,
            superadmin,
            member,
            _github: github,
        }
    }

    pub async fn send(&self, method: Method, path: &str, body: Option<&Value>) -> (StatusCode, Value) {
        let response = self
            .office
            .request(method, &format!("{API}{path}"), &self.superadmin, body)
            .await;

        (response.status, response.body)
    }

    pub async fn floor_plan(&self) -> Value {
        let (status, floor_plan) = self.send(Method::GET, "/floor-plan", None).await;
        assert_eq!(status, StatusCode::OK);

        floor_plan
    }

    /// A saved agent as its form opens it, without its id.
    pub async fn agent_changes(&self, agent_id: &str) -> Value {
        let (_, roster) = self.send(Method::GET, "/roster", None).await;
        let agents = roster["agents"].as_array().unwrap();

        without_id(agents.iter().find(|agent| agent["id"] == agent_id).unwrap().clone())
    }

    pub fn read_file(&self, path: &str) -> String {
        std::fs::read_to_string(self.workspace.path().join(path)).unwrap()
    }

    pub fn write_file(&self, path: &str, text: &str) {
        std::fs::write(self.workspace.path().join(path), text).unwrap();
    }

    pub fn has_file(&self, path: &str) -> bool {
        self.workspace.path().join(path).exists()
    }
}

fn bearer(session: &Value) -> String {
    format!("Bearer {}", session["accessToken"].as_str().unwrap())
}
