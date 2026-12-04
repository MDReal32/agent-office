import { z } from "zod";

import { workspacePathSchema } from "./workspace-path.schema";
import { writerConfigSchema } from "./writer-config.schema";

export const officeConfigSchema = z
  .strictObject({
    agents: workspacePathSchema.default(".claude/agents"),
    coordinator: z.strictObject({
      agent: z.string().min(1),
      department: z.string().min(1).optional(),
      model: z.string().min(1).optional(),
      person: workspacePathSchema.optional(),
      instructions: workspacePathSchema.optional()
    }),
    assistant: z.strictObject({ person: workspacePathSchema.optional() }).prefault({}),
    rooms: z.record(z.string().min(1), z.array(z.string().min(1))).default({}),
    "sign-in": z.strictObject({ "github-org": z.string().min(1).optional() }).prefault({}),
    writers: z.record(z.string().min(1), writerConfigSchema).default({})
  })
  .transform(({ "sign-in": signIn, ...config }) => ({
    ...config,
    signIn: { githubOrg: signIn["github-org"] ?? null }
  }));
