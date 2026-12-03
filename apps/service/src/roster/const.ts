import { FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX } from "@agent-office/api";

import { FOUNDERS_ROOM, LOBBY_ROOM } from "../floor-plan/const";

export const RESERVED_ROOM_IDS = [FOUNDERS_ROOM.id, LOBBY_ROOM.id];

export const RESERVED_AGENT_PREFIXES = [FOUNDER_DESK_PREFIX, SESSION_DESK_PREFIX];

export const TOOLS_SEPARATOR = ", ";
