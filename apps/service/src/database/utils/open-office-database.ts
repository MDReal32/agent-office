import { existsSync } from "node:fs";

import { Logger } from "@nestjs/common";

import { IN_MEMORY_DATABASE } from "../const";
import { importLegacyData } from "./import-legacy-data";
import { openDatabase } from "./open-database";
import { restrictToOwner } from "./restrict-to-owner";

const WAL_FILE_SUFFIXES = ["", "-wal", "-shm"];

/**
 * Opens and migrates the office's database, readable by its owner only. When the office itself
 * creates it, it takes in the old data folder once, when there is one, so the superadmin and the
 * history carry over; setup passes no folder, since it may set up a workspace that never had one.
 */
export const openOfficeDatabase = (file: string, legacyDataDirectory: string | null) => {
  const logger = new Logger("OfficeDatabase");
  const { database, startVersion } = openDatabase(file);
  if (file !== IN_MEMORY_DATABASE) {
    restrictToOwner(WAL_FILE_SUFFIXES.map(suffix => `${file}${suffix}`));
  }

  if (startVersion === 0 && legacyDataDirectory && existsSync(legacyDataDirectory)) {
    const imported = importLegacyData(database, legacyDataDirectory);
    logger.log({ message: "imported the old data folder into the new database", legacyDataDirectory, ...imported });
  }

  return database;
};
