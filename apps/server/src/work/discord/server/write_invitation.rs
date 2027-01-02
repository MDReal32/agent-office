use super::permission::Permission;
use super::sum_permissions::sum_permissions;

/// The address where the owner lets a bot into their server, with no more than it needs.
pub fn write_invitation(application_id: &str, permissions: &[Permission]) -> String {
    format!(
        "https://discord.com/oauth2/authorize?client_id={application_id}&scope=bot&permissions={}",
        sum_permissions(permissions)
    )
}
