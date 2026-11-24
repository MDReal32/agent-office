import { SESSION_DESK_PREFIX } from "@example-org/office-api";

import { SESSION_DESK_ID_LENGTH } from "../const";

export const sessionDeskId = (sessionId: string) =>
  `${SESSION_DESK_PREFIX}${sessionId.slice(0, SESSION_DESK_ID_LENGTH)}`;
