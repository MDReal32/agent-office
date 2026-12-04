import { createZodDto } from "nestjs-zod";

import { agentParamsSchema } from "../schema/agent-params.schema";

export class AgentParamsDto extends createZodDto(agentParamsSchema) {}
