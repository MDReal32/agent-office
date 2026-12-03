import { createZodDto } from "nestjs-zod";

import { rosterRoomSchema } from "../schema/roster-room.schema";

export class RosterRoomDto extends createZodDto(rosterRoomSchema) {}
