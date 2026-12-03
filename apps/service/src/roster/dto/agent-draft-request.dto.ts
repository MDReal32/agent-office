import { createZodDto } from "nestjs-zod";

import { agentDraftRequestSchema } from "../schema/agent-draft-request.schema";

export class AgentDraftRequestDto extends createZodDto(agentDraftRequestSchema) {}
