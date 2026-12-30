import { FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX } from "@agent-office/api";

import { addTarget } from "./add-target";
import { ASSISTANT_ROLE } from "./const";
import { formatCoordination } from "./format-coordination";
import { formatRoomName } from "./format-room-name";
import { splitAgentTarget } from "./split-agent-target";
import { splitRepositoryId } from "./split-repository-id";
import type { NamedOccupant } from "./types/named-occupant";

/**
 * Names an occupant the way the departments sign their messages: `pm-coordinator` becomes
 * `PM coordinator` and `qa-e2e` becomes `QA e2e`, and a role made for a target shows it in brackets
 * (`ba-assistant--store` becomes `BA assistant (store)`). A home's coordinators are
 * named by what they coordinate, a session's desk is the `Assistant`, and a
 * founder is the name they signed in as, such as their GitHub login. Anyone outside a department
 * keeps their id, capitalized. An agent of a home's repository says whose it is, `Reviewer of shop`.
 */
export const formatOccupantName = ({
  id,
  department,
  coordination,
  repository
}: Pick<NamedOccupant, "id" | "department" | "coordination" | "repository">): string => {
  if (repository) {
    return `${formatOccupantName({ id: splitRepositoryId(id).ownId, department })} of ${repository}`;
  }
  const coordinates = formatCoordination(coordination);
  if (coordinates) {
    return coordinates;
  }
  if (id.startsWith(SESSION_DESK_PREFIX)) {
    return formatRoomName(ASSISTANT_ROLE);
  }
  if (id.startsWith(FOUNDER_DESK_PREFIX)) {
    return id.slice(FOUNDER_DESK_PREFIX.length);
  }

  const { base, target } = splitAgentTarget(id);
  const prefix = `${department}-`;
  if (!department || !base.startsWith(prefix)) {
    return formatRoomName(id);
  }

  return addTarget(`${formatRoomName(department)} ${base.slice(prefix.length).replaceAll("-", " ")}`, target);
};
