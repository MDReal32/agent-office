import { z } from "zod";

export const agentSessionsRecordSchema = z.record(z.string().min(1), z.string().min(1));
