export const DATABASE = Symbol("DATABASE");

/**
 * The path of the office's database, or `:memory:` for one that lives only as long as the process.
 */
export const DATABASE_FILE = Symbol("DATABASE_FILE");

/**
 * The data folder the office kept its files in before the database, imported once into a new one.
 */
export const LEGACY_DATA_DIRECTORY = Symbol("LEGACY_DATA_DIRECTORY");

export const DATABASE_FILE_NAME = "agent-office.db";

export const IN_MEMORY_DATABASE = ":memory:";

export const LEGACY_DATA_DIRECTORY_NAME = "data";

/**
 * Where the data folder kept each thing, relative to it.
 */
export const LEGACY_DATA_FILES = {
  superadmin: "superadmin.json",
  chat: "history/chat.jsonl",
  pmSession: "history/pm-session.json",
  agentSessions: "history/agent-sessions.json",
  images: "history/images"
} as const;

/**
 * The database's schema, one migration per version, applied in order from the version it is at. A
 * migration is never changed once it has shipped; a change to the schema is a new one at the end.
 */
export const MIGRATIONS = [
  `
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
  `,
  `
  CREATE TABLE access_tokens (
    token_hash TEXT PRIMARY KEY,
    founder_desk_id TEXT NOT NULL,
    expires_at INTEGER NOT NULL
  );
  `,
  `
  CREATE TABLE settings (
    name TEXT PRIMARY KEY,
    value TEXT NOT NULL
  );
  `
];
