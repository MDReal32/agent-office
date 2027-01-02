pub const DATABASE_FILE_NAME: &str = "agent-office.db";

/// SQLite keeps a write-ahead log and its index beside the database while it is open.
pub const DATABASE_FILE_SUFFIXES: [&str; 3] = ["", "-wal", "-shm"];
