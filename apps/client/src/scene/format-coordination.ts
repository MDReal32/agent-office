import type { Coordination } from "@agent-office/api";

/**
 * A coordinator's role, such as `Master coordinator` or `Coordinator of shop`, or null for the one of an
 * office with nothing else to coordinate, who goes by their own id.
 */
export const formatCoordination = (coordination: Coordination | undefined) => {
  if (coordination?.isMaster) {
    return "Master coordinator";
  }

  return coordination?.repository ? `Coordinator of ${coordination.repository}` : null;
};
