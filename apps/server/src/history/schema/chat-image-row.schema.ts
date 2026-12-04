import { z } from "zod";

export const chatImageRowSchema = z.object({ bytes: z.instanceof(Uint8Array) });
