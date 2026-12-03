import { IN_MEMORY_DATABASE } from "../const";
import { openDatabase } from "../utils/open-database";

/**
 * A new, migrated database that lives only in memory.
 */
export const openTestDatabase = () => openDatabase(IN_MEMORY_DATABASE).database;
