import { readFileSync, writeFileSync } from "node:fs";

import type { RosterRoom } from "@agent-office/api";
import { parseDocument } from "yaml";

const ROOMS_KEY = "rooms";

/**
 * Sets a room's departments in an `office.yml`, adding the room when it isn't there and keeping the
 * rest of the file, its comments included, as it was.
 */
export const writeRoomDepartments = (configFile: string, room: RosterRoom) => {
  const document = parseDocument(readFileSync(configFile, "utf8"));
  const departments = document.createNode(room.departments);
  departments.flow = true;
  document.setIn([ROOMS_KEY, room.id], departments);

  writeFileSync(configFile, document.toString({ flowCollectionPadding: false }));
};
