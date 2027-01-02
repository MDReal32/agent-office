use std::path::Path;
use std::sync::Arc;

use tempfile::TempDir;
use tokio::sync::Mutex;

use crate::programs::constants::GIT;
use crate::programs::program_runner::ProgramRunner;
use crate::programs::run_program::run_program;
use crate::work::repository::project_repository::ProjectRepository;
use crate::workspace::project_config::ProjectConfig;
use crate::workspace::worktree_mode::WorktreeMode;

/// A git repository in a temporary folder, standing for a step's clone, with the project it belongs to.
pub struct TestProject {
    folder: TempDir,
    pub repository: ProjectRepository,
}

impl TestProject {
    pub async fn start() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let repository = ProjectRepository {
            name: "shop".to_owned(),
            config: ProjectConfig::default(),
            project_directory: folder.path().to_path_buf(),
            folder: folder.path().join(".office"),
            programs: ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory))),
            hub_lock: Mutex::new(()),
            worktrees: WorktreeMode::On,
            shared_folder: Arc::default(),
        };
        let project = Self { folder, repository };
        project.git(&["init", "--quiet", "-b", "main"]).await;
        project.git(&["config", "user.name", "Owner"]).await;
        project.git(&["config", "user.email", "owner@example.com"]).await;

        project
    }

    pub fn path(&self) -> &Path {
        self.folder.path()
    }

    pub fn write(&self, path: &str, content: &str) {
        let file = self.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, content).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.path().join(path)).unwrap()
    }

    pub fn remove(&self, path: &str) {
        std::fs::remove_file(self.path().join(path)).unwrap();
    }

    /// Commits every change and gives the new commit's id.
    pub async fn commit(&self, message: &str) -> String {
        self.git(&["add", "--all"]).await;
        self.git(&["commit", "--quiet", "-m", message]).await;

        self.git(&["rev-parse", "HEAD"]).await
    }

    pub async fn git(&self, arguments: &[&str]) -> String {
        let arguments = ["-c", "commit.gpgsign=false"]
            .iter()
            .chain(arguments)
            .map(|&argument| argument.to_owned())
            .collect();

        run_program(GIT, arguments, self.path().to_path_buf()).await.unwrap()
    }
}
