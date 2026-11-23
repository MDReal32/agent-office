import type { OFFICE_EVENT } from "../const";

/**
 * `actorId` is null when the denied call came from an agent the office could not place.
 */
export interface PermissionDeniedEvent {
  type: typeof OFFICE_EVENT.permissionDenied;
  actorId: string | null;
  tool: string;
}
