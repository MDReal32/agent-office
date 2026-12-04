import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { PROJECT_NOTES_FILE, PROJECT_NOTES_MAX_LENGTH } from "../const";

export const readProjectNotes = (workspaceRoot: string) => {
  const notesFile = join(workspaceRoot, PROJECT_NOTES_FILE);
  if (!existsSync(notesFile)) {
    return null;
  }

  return readFileSync(notesFile, "utf8").slice(0, PROJECT_NOTES_MAX_LENGTH);
};
