use super::entrance::Entrance;
use crate::workspace::office_config::OfficeConfig;

/// Who `office.yml` lets in: an office home's owner, or the members of a workspace's organization.
pub fn find_entrance(config: &OfficeConfig) -> Option<Entrance> {
    let owner = config.office.as_ref().and_then(|office| office.owner.clone());

    owner
        .map(Entrance::Owner)
        .or_else(|| config.sign_in.github_org.clone().map(Entrance::Members))
}
