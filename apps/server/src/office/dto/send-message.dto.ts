import { createZodDto } from "nestjs-zod";

import { sendMessageSchema } from "../schema/send-message.schema";

export class SendMessageDto extends createZodDto(sendMessageSchema) {}
