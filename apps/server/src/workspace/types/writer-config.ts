import type { z } from "zod";

import type { writerConfigSchema } from "../schema/writer-config.schema";

export type WriterConfig = z.output<typeof writerConfigSchema>;
