use std::path::Path;
use std::sync::Arc;

use super::constants::REPOSITORIES_DIRECTORY;
use super::home_offices::HomeOffices;
use super::office_config::OfficeConfig;
use super::read_repository_office::read_repository_office;
use super::read_repository_projects::read_repository_projects;

/// Reads the office of each repository a home lists. One that can't be read is left out with its reason,
/// so that a mistake in one repository never keeps the others from working.
pub fn read_home_offices(home: &Path, config: &OfficeConfig) -> HomeOffices {
    let mut read = HomeOffices::default();
    let desk_of = |name: &str| {
        if config.needs_master() {
            format!("{name}-coordinator")
        } else {
            config.coordinator.agent.clone()
        }
    };
    for name in config.repos.keys() {
        let root = home.join(REPOSITORIES_DIRECTORY).join(name);
        let office = match read_repository_office(name, &root, desk_of(name), &config.work) {
            Ok(office) => Arc::new(office),
            Err(error) => {
                read.broken.insert(name.clone(), error.to_string());
                continue;
            }
        };
        let projects = read_repository_projects(&office).and_then(|projects| {
            match projects.keys().find(|project| read.projects.contains_key(*project)) {
                Some(project) => Err(format!("another repository has a project called {project} too")),
                None => Ok(projects),
            }
        });
        match projects {
            Ok(projects) => {
                for (project, config) in projects {
                    read.by_project.insert(project.clone(), office.clone());
                    read.projects.insert(project, config);
                }
                read.offices.push(office);
            }
            Err(problem) => {
                read.broken.insert(name.clone(), problem);
            }
        }
    }

    read
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::read_home_offices;
    use crate::workspace::constants::OFFICE_CONFIG_FILE;
    use crate::workspace::office_config::OfficeConfig;
    use crate::workspace::worktree_mode::WorktreeMode;

    fn write_office(home: &Path, repository: &str, config: Option<&str>) {
        let file = home.join("repos").join(repository).join(OFFICE_CONFIG_FILE);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        if let Some(config) = config {
            std::fs::write(file, config).unwrap();
        }
    }

    #[test]
    fn reads_each_repositorys_own_office_and_goes_on_without_a_broken_one() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path();
        write_office(
            root,
            "shop",
            Some(
                "coordinator: {agent: lead}
work: {model: sonnet, projects: {shop: {base-branch: next}, admin: {directory: apps/admin}}}",
            ),
        );
        write_office(root, "blog", None);
        write_office(root, "wiki", Some("rooms: {}"));
        write_office(
            root,
            "docs",
            Some("coordinator: {agent: lead}\nwork: {projects: {docs: {directory: ../blog}}}"),
        );
        write_office(
            root,
            "copy",
            Some("coordinator: {agent: lead}\nwork: {projects: {shop: {}}}"),
        );
        let config: OfficeConfig = serde_norway::from_str(
            "coordinator: {agent: coordinator}
office: {name: Example}
work: {model: opus, backup-model: haiku, worktrees: 'on'}
repos:
  shop: {github: example-org/shop}
  blog: {github: octocat/blog}
  wiki: {github: octocat/wiki}
  docs: {github: octocat/docs}
  copy: {github: octocat/copy}
",
        )
        .unwrap();

        let read = read_home_offices(root, &config);

        assert_eq!(read.projects.keys().collect::<Vec<_>>(), ["shop", "admin", "blog"]);
        assert_eq!(read.projects["shop"].base_branch.as_deref(), Some("next"));
        assert_eq!(read.projects["shop"].worktrees, Some(WorktreeMode::On));
        assert!(
            read.projects["admin"]
                .directory
                .as_ref()
                .unwrap()
                .ends_with("repos/shop/apps/admin")
        );
        assert_eq!(read.by_project["admin"].name, "shop");
        let work = |project: &str| {
            let work = &read.by_project[project].config.work;
            (work.model.clone(), work.backup_model.clone())
        };
        assert_eq!(work("shop"), ("sonnet".to_owned(), Some("opus".to_owned())));
        assert_eq!(work("blog"), ("opus".to_owned(), Some("haiku".to_owned())));
        assert_eq!(read.offices[1].config.coordinator.agent, "coordinator");
        assert_eq!(read.offices[1].coordinator_desk, "blog-coordinator");
        assert!(read.broken["wiki"].contains("coordinator: is required"));
        assert!(read.broken["docs"].contains("work.projects.docs.directory"));
        assert!(read.broken["copy"].contains("a project called shop too"));
    }
}
