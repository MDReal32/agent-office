use super::permission::Permission;

pub const ADMINISTRATOR: u64 = 1 << 3;

const fn permission(shift: u32, name: &'static str) -> Permission {
    Permission { bit: 1 << shift, name }
}

/// The least the coordinator's bot needs: to read and write in the tasks' threads and the ideas, and
/// to open and close them.
pub const COORDINATOR_PERMISSIONS: [Permission; 7] = [
    permission(6, "Add Reactions"),
    permission(10, "View Channels"),
    permission(11, "Send Messages"),
    permission(15, "Attach Files"),
    permission(16, "Read Message History"),
    permission(34, "Manage Threads"),
    permission(38, "Send Messages in Threads"),
];

/// The least the manager's bot needs: to make the channels, the roles, the tasks' threads and the
/// webhook the agents speak through, and to see whether a word got there.
pub const MANAGER_PERMISSIONS: [Permission; 6] = [
    permission(4, "Manage Channels"),
    permission(10, "View Channels"),
    permission(16, "Read Message History"),
    permission(28, "Manage Roles"),
    permission(29, "Manage Webhooks"),
    permission(35, "Create Public Threads"),
];
