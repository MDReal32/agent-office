use std::path::PathBuf;

use serde_json::json;

use super::constants::REPOSITORY_COORDINATOR_INSTRUCTIONS;
use super::read_own_coordinator::read_own_coordinator;
use super::session_error::SessionError;
use super::session_role::SessionRole;
use crate::workspace::repository_office::RepositoryOffice;

/// The coordinator of one repository in a home, as the master coordinator talks with it. Claude Code
/// refuses it to read the `others`, which are the other repositories and what the office keeps for itself.
pub fn build_repository_coordinator_role(
    office: &RepositoryOffice,
    others: &[PathBuf],
) -> Result<SessionRole, SessionError> {
    let own = read_own_coordinator(&office.root, &office.config)?;
    let work = &office.config.work;
    let denied: Vec<String> = others
        .iter()
        .map(|place| format!("Read(/{}/**)", place.display()))
        .collect();
    let instructions = [
        Some(REPOSITORY_COORDINATOR_INSTRUCTIONS.replace("{repository}", &office.name)),
        own.instructions,
    ];

    Ok(SessionRole {
        agent: None,
        backup_model: own.backup_model.or_else(|| work.backup_model.clone()),
        model: own.model.or_else(|| Some(work.model.clone())),
        effort: own.effort.or(Some(work.effort)),
        instructions: instructions.into_iter().flatten().collect::<Vec<_>>().join("\n\n"),
        settings: Some(json!({ "permissions": { "deny": denied } })),
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::build_repository_coordinator_role;
    use crate::workspace::read_repository_office::read_repository_office;
    use crate::workspace::work_config::WorkConfig;

    #[test]
    fn is_the_repositorys_own_and_keeps_to_it() {
        let home = tempfile::tempdir().unwrap();
        let shop = home.path().join("repos/shop");
        std::fs::create_dir_all(shop.join(".claude/agents")).unwrap();
        std::fs::write(
            shop.join(".claude/agents/coordinator.md"),
            "---\nname: coordinator\nmodel: haiku\n---\n\nThe shop comes first.\n",
        )
        .unwrap();
        let office =
            read_repository_office("shop", &shop, "shop-coordinator".to_owned(), &WorkConfig::default()).unwrap();

        let role = build_repository_coordinator_role(&office, &[PathBuf::from("/home/repos/blog")]).unwrap();

        assert_eq!(role.model.as_deref(), Some("haiku"));
        assert_eq!(role.backup_model.as_deref(), Some("opus"));
        assert!(role.instructions.contains("coordinator of the repository `shop`"));
        assert!(role.instructions.ends_with("The shop comes first."));
        assert_eq!(
            role.settings.unwrap()["permissions"]["deny"][0],
            "Read(//home/repos/blog/**)"
        );
    }
}
