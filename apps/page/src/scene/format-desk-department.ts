import type { Occupant } from "@example-org/office-api";

import { formatRoomName } from "./format-room-name";

/**
 * The department a desk names above its role, only in a room that departments share, such as
 * management, where the room sign doesn't say it.
 */
export const formatDeskDepartment = ({ roomId, department }: Occupant) =>
  department && department !== roomId ? formatRoomName(department) : null;
