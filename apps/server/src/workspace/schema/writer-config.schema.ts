import { z } from "zod";

import { workspacePathSchema } from "./workspace-path.schema";

/**
 * An agent allowed to change the workspace: the folders its file tools may write in, the programs it
 * may run with any arguments, the commands it may run exactly as written, and whether its requests
 * wait for the office to be free and the checkout clean.
 */
export const writerConfigSchema = z
  .strictObject({
    paths: z.array(workspacePathSchema).min(1),
    programs: z.array(z.string().regex(/^[\w.-]+$/, "must be a program's name")).default([]),
    commands: z.array(z.string().min(1)).default([]),
    "clean-checkout": z.boolean().default(false)
  })
  .transform(({ "clean-checkout": cleanCheckout, ...writer }) => ({ ...writer, cleanCheckout }));
