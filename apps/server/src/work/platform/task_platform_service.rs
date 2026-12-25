use serde_json::{Value, json};

use crate::programs::constants::GITHUB_CLI;
use crate::work::repository::project_repository::ProjectRepository;
use crate::work::secrets::secret_reader_service::SecretReaderService;
use crate::work::tasks::platform_task::PlatformTask;
use crate::work::tasks::work_task::WorkTask;
use crate::workspace::task_platform_config::TaskPlatformConfig;

/// Writes the office's tasks down in the platform a project is configured with. The office's own list
/// is what it works by, so a platform that can't be reached holds nothing up.
#[derive(Debug)]
pub struct TaskPlatformService {
    pub http: reqwest::Client,
    pub secrets: SecretReaderService,
    pub clickup_url: String,
}

impl TaskPlatformService {
    pub async fn add(
        &self,
        repository: &ProjectRepository,
        task: &WorkTask,
        feature_title: &str,
    ) -> Result<Option<PlatformTask>, String> {
        let body = describe(task, feature_title);
        match &repository.config.tasks {
            None => Ok(None),
            Some(TaskPlatformConfig::Github) => {
                let url = run_gh(
                    repository,
                    &["issue", "create", "--title", &task.title, "--body", &body],
                )
                .await?;
                let id = url.rsplit('/').next().unwrap_or_default().to_owned();
                Ok(Some(PlatformTask { id, url }))
            }
            Some(TaskPlatformConfig::Clickup {
                list, token_variable, ..
            }) => {
                let request = self.http.post(format!("{}/list/{list}/task", self.clickup_url));
                let answer = self
                    .send(
                        request.json(&json!({ "name": task.title, "markdown_content": body })),
                        token_variable,
                    )
                    .await?;
                let text = |name: &str| answer[name].as_str().unwrap_or_default().to_owned();
                Ok(Some(PlatformTask {
                    id: text("id"),
                    url: text("url"),
                }))
            }
        }
    }

    pub async fn finish(&self, repository: &ProjectRepository, task: &PlatformTask) -> Result<(), String> {
        match &repository.config.tasks {
            None => Ok(()),
            Some(TaskPlatformConfig::Github) => run_gh(repository, &["issue", "close", &task.id]).await.map(|_| ()),
            Some(TaskPlatformConfig::Clickup {
                token_variable,
                done_status,
                ..
            }) => {
                let request = self.http.put(format!("{}/task/{}", self.clickup_url, task.id));
                self.send(request.json(&json!({ "status": done_status })), token_variable)
                    .await
                    .map(|_| ())
            }
        }
    }

    async fn send(&self, request: reqwest::RequestBuilder, token_variable: &str) -> Result<Value, String> {
        let token = self
            .secrets
            .read(token_variable)
            .await
            .ok_or_else(|| format!("{token_variable} isn't set"))?;
        let response = request
            .header(reqwest::header::AUTHORIZATION, token)
            .send()
            .await
            .map_err(|error| error.without_url().to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("the task platform answered {status}"));
        }

        response.json().await.map_err(|error| error.without_url().to_string())
    }
}

async fn run_gh(repository: &ProjectRepository, arguments: &[&str]) -> Result<String, String> {
    repository
        .programs
        .run(GITHUB_CLI, arguments, &repository.hub())
        .await
        .map_err(|error| error.to_string())
}

fn describe(task: &WorkTask, feature_title: &str) -> String {
    let acceptance: Vec<String> = task.acceptance.iter().map(|point| format!("- {point}")).collect();

    format!(
        "Part of: {feature_title}\n\n{}\n\n{}",
        task.description,
        acceptance.join("\n")
    )
    .trim()
    .to_owned()
}
