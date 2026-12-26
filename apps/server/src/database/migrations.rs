/// The database's schema, one migration per version, applied in order from the version it is at. A
/// migration is never changed once it has shipped; a change to the schema is a new one at the end.
/// The first three are the Nest server's, whose databases the office still opens.
pub const MIGRATIONS: [&str; 7] = [
    "
  CREATE TABLE superadmin (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    login TEXT NOT NULL
  );
  CREATE TABLE chat_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    actor_id TEXT NOT NULL,
    text TEXT NOT NULL,
    conversation_id TEXT,
    image_ids TEXT
  );
  CREATE TABLE chat_images (
    id TEXT PRIMARY KEY,
    media_type TEXT NOT NULL,
    bytes BLOB NOT NULL
  );
  CREATE TABLE pm_session (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    session_id TEXT NOT NULL
  );
  CREATE TABLE agent_sessions (
    agent_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL
  );
  CREATE TABLE hires (
    agent_id TEXT PRIMARY KEY,
    agent TEXT NOT NULL,
    room TEXT,
    pull_request_number INTEGER NOT NULL,
    pull_request_url TEXT NOT NULL
  );
  ",
    "
  CREATE TABLE access_tokens (
    token_hash TEXT PRIMARY KEY,
    founder_desk_id TEXT NOT NULL,
    expires_at INTEGER NOT NULL
  );
  ",
    "
  CREATE TABLE settings (
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL
  );
  ",
    "
  CREATE TABLE work_features (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    body TEXT NOT NULL
  );
  CREATE TABLE work_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    body TEXT NOT NULL
  );
  CREATE TABLE work_values (
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL
  );
  CREATE TABLE work_notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    body TEXT NOT NULL
  );
  CREATE TABLE work_inbox (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_id TEXT NOT NULL UNIQUE,
    text TEXT NOT NULL,
    handled INTEGER NOT NULL DEFAULT 0
  );
  ",
    "
  ALTER TABLE work_inbox ADD COLUMN image_ids TEXT NOT NULL DEFAULT '[]';
  ",
    "
  CREATE TABLE work_talk (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    feature_id INTEGER NOT NULL,
    is_due INTEGER NOT NULL DEFAULT 0,
    body TEXT NOT NULL
  );
  CREATE INDEX work_talk_feature ON work_talk (feature_id);
  CREATE INDEX work_talk_due ON work_talk (is_due) WHERE is_due = 1;
  CREATE TABLE work_questions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    body TEXT NOT NULL
  );
  ",
    "
  CREATE TABLE work_ideas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    body TEXT NOT NULL
  );
  ",
];
