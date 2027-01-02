/// What installs a workspace's npm packages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageManager {
    Npm,
    Yarn,
    YarnClassic,
    Pnpm,
    Bun,
}

impl PackageManager {
    pub fn program(self) -> &'static str {
        match self {
            PackageManager::Npm => "npm",
            PackageManager::Yarn | PackageManager::YarnClassic => "yarn",
            PackageManager::Pnpm => "pnpm",
            PackageManager::Bun => "bun",
        }
    }

    /// Adds a dev dependency to the workspace's root. Yarn 1 and pnpm refuse the root of a monorepo
    /// unless they are told it is meant.
    pub fn add_dev_dependency_args(self, is_monorepo: bool) -> Vec<&'static str> {
        match self {
            PackageManager::Npm => vec!["install", "--save-dev"],
            PackageManager::Yarn | PackageManager::Bun => vec!["add", "--dev"],
            PackageManager::YarnClassic if is_monorepo => vec!["add", "--dev", "--ignore-workspace-root-check"],
            PackageManager::YarnClassic => vec!["add", "--dev"],
            PackageManager::Pnpm if is_monorepo => vec!["add", "--save-dev", "--workspace-root"],
            PackageManager::Pnpm => vec!["add", "--save-dev"],
        }
    }

    pub fn run_script_command(self, script: &str) -> String {
        match self {
            PackageManager::Npm => format!("npm run {script}"),
            PackageManager::Yarn | PackageManager::YarnClassic => format!("yarn {script}"),
            PackageManager::Pnpm => format!("pnpm {script}"),
            PackageManager::Bun => format!("bun run {script}"),
        }
    }
}
