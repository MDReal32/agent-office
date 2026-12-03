import { createZodDto } from "nestjs-zod";

import { roomParamsSchema } from "../schema/room-params.schema";

export class RoomParamsDto extends createZodDto(roomParamsSchema) {}
