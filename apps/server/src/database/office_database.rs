use std::sync::{Arc, Mutex};

use rusqlite::Connection;

/// The office's database, shared by every service. SQLite serves one writer at a time, and the
/// office's queries are short, so one connection behind a lock is enough.
pub type OfficeDatabase = Arc<Mutex<Connection>>;
