use super::permission::Permission;

pub const ADMINISTRATOR: u64 = 1 << 3;

const fn permission(shift: u32, name: &'static str) -> Permission {
    Permission { bit: 1 << shift, name }
}

/// The least the office's bot needs: to make the channels, the roles, the threads and the webhook the
/// agents speak through, to read and write there, and to open and close the threads.
pub const BOT_PERMISSIONS: [Permission; 10] = [
    permission(4, "Manage Channels"),
    permission(10, "View Channels"),
    permission(11, "Send Messages"),
    permission(15, "Attach Files"),
    permission(16, "Read Message History"),
    permission(28, "Manage Roles"),
    permission(29, "Manage Webhooks"),
    permission(34, "Manage Threads"),
    permission(35, "Create Public Threads"),
    permission(38, "Send Messages in Threads"),
];
