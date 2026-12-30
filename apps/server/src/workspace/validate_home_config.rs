use super::is_workspace_path::is_workspace_path;
use super::office_config::OfficeConfig;
use crate::github::is_github_login::is_github_login;
use crate::validation::require_filled::require_filled as check_filled;

/// Checks what only an office home's `office.yml` has: the office itself and its repositories.
pub fn validate_home_config(config: &OfficeConfig) -> Result<(), String> {
    if let Some(office) = &config.office {
        if let Some(name) = &office.name {
            check_filled("office.name", name)?;
        }
        if office.owner.as_ref().is_some_and(|owner| !is_github_login(owner)) {
            return Err("office.owner: must be a GitHub user's login".to_owned());
        }
        if let Some(update) = &office.update {
            check_filled("office.update.project", &update.project)?;
            check_filled("office.update.build", &update.build)?;
            if !is_workspace_path(&update.executable) {
                return Err("office.update.executable: must be a path inside the project".to_owned());
            }
        }
        if config.sign_in.github_org.is_some() {
            return Err(
                "sign-in: the office's owner signs in here; an organization goes into its repository's own office.yml"
                    .to_owned(),
            );
        }
    }
    if !config.repos.is_empty() && !config.work.projects.is_empty() {
        return Err("work.projects: each repository says in its own office.yml what is worked on in it".to_owned());
    }
    for (name, repository) in &config.repos {
        if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
            return Err(format!("repos.{name}: must be the name of a folder in repos/"));
        }
        let is_address = repository
            .github
            .split_once('/')
            .is_some_and(|(owner, name)| is_github_login(owner) && !name.is_empty() && !name.contains('/'));
        if !is_address {
            return Err(format!(
                "repos.{name}.github: must be owner/name, as in its GitHub address"
            ));
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_home_config;
    use crate::workspace::office_config::OfficeConfig;

    fn problem_of(config: &str) -> Option<String> {
        let config: OfficeConfig = serde_norway::from_str(&format!("coordinator: {{agent: pm}}\n{config}")).unwrap();

        validate_home_config(&config).err()
    }

    #[test]
    fn takes_an_office_with_repositories_of_different_owners() {
        let config = "office: {name: Example, owner: octocat}
repos:
  shop: {github: example-org/shop}
  blog: {github: octocat/blog.example}
";

        assert_eq!(problem_of(config), None);
    }

    #[test]
    fn names_what_is_wrong() {
        for (config, field) in [
            ("office: {name: \"\"}", "office.name"),
            ("office: {owner: not a login}", "office.owner"),
            (
                "office: {update: {project: shop, build: \"\", executable: shop}}",
                "office.update.build",
            ),
            (
                "office: {update: {project: shop, build: make, executable: ../shop}}",
                "office.update.executable",
            ),
            (
                "office: {owner: octocat}\nsign-in: {github-org: example-org}",
                "sign-in",
            ),
            ("repos: {../shop: {github: example-org/shop}}", "repos.../shop"),
            ("repos: {shop: {github: shop}}", "repos.shop.github"),
            (
                "repos: {shop: {github: example-org/shop}}\nwork: {projects: {shop: {}}}",
                "work.projects",
            ),
            ("repos: {shop: {github: example-org/shop/x}}", "repos.shop.github"),
        ] {
            let problem = problem_of(config).unwrap();
            assert!(problem.starts_with(&format!("{field}:")), "{problem}");
        }
    }
}
