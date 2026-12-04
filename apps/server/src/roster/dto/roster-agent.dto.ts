import { createZodDto } from "nestjs-zod";

import { rosterAgentSchema } from "../schema/roster-agent.schema";

export class RosterAgentDto extends createZodDto(rosterAgentSchema) {}
