import type { DatabaseSync } from "node:sqlite";

import { MIGRATIONS } from "../const";
import { schemaVersionRowSchema } from "../schema/schema-version-row.schema";
import { runInTransaction } from "./run-in-transaction";

/**
 * Brings the database's schema up to the newest version, each migration in a transaction of its own,
 * and answers the version it was at before, 0 for a new database.
 */
export const migrateDatabase = (database: DatabaseSync) => {
  database.exec("CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL)");
  const row = database.prepare("SELECT version FROM schema_version").get();
  const startVersion = row ? schemaVersionRowSchema.parse(row).version : 0;
  if (!row) {
    database.prepare("INSERT INTO schema_version (version) VALUES (0)").run();
  }

  MIGRATIONS.slice(startVersion).forEach((migration, index) => {
    runInTransaction(database, () => {
      database.exec(migration);
      database.prepare("UPDATE schema_version SET version = ?").run(startVersion + index + 1);
    });
  });

  return startVersion;
};
