import type { DatabaseSync } from "node:sqlite";

/**
 * Runs `change` in one transaction, rolled back when it throws.
 */
export const runInTransaction = <Result>(database: DatabaseSync, change: () => Result) => {
  database.exec("BEGIN");
  try {
    const result = change();
    database.exec("COMMIT");
    return result;
  } catch (error) {
    database.exec("ROLLBACK");
    throw error;
  }
};
