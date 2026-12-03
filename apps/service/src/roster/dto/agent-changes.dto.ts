import { createZodDto } from "nestjs-zod";

import { agentChangesSchema } from "../schema/agent-changes.schema";

export class AgentChangesDto extends createZodDto(agentChangesSchema) {}
