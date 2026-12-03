import { createZodDto } from "nestjs-zod";

import { agentDraftSchema } from "../../roster/schema/agent-draft.schema";

export class AgentHireDto extends createZodDto(agentDraftSchema) {}
