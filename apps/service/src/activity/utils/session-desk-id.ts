import { SESSION_DESK_ID_LENGTH, SESSION_DESK_PREFIX } from "../const";

export const sessionDeskId = (sessionId: string) =>
  `${SESSION_DESK_PREFIX}${sessionId.slice(0, SESSION_DESK_ID_LENGTH)}`;
