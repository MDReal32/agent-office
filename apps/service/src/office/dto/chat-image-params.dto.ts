import { createZodDto } from "nestjs-zod";

import { chatImageParamsSchema } from "../schema/chat-image-params.schema";

export class ChatImageParamsDto extends createZodDto(chatImageParamsSchema) {}
