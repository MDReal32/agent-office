use super::permission::Permission;

/// The permissions as the one number an invitation carries.
pub fn sum_permissions(permissions: &[Permission]) -> u64 {
    permissions.iter().fold(0, |sum, permission| sum | permission.bit)
}
