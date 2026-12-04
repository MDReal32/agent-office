import { DatabaseSync } from "node:sqlite";

import { IN_MEMORY_DATABASE } from "../const";
import { migrateDatabase } from "./migrate-database";

/**
 * Opens the office's database, a file kept readable by its owner only, and migrates it. It answers the
 * database and the schema version it was at before, 0 for a new one.
 */
export const openDatabase = (file: string) => {
  const database = new DatabaseSync(file, { enableForeignKeyConstraints: true });
  if (file !== IN_MEMORY_DATABASE) {
    database.exec("PRAGMA journal_mode = WAL");
  }

  return { database, startVersion: migrateDatabase(database) };
};
