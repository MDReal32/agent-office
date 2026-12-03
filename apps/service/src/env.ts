import { createEnv } from "@t3-oss/env-core";
import { z } from "zod";

import { isLoopbackHostname } from "./access/utils/is-loopback-hostname";
import { DEFAULT_AGENT_OFFICE_URL } from "./const";

export const env = createEnv({
  server: {
    AGENT_OFFICE_URL: z
      .url()
      .refine(url => isLoopbackHostname(new URL(url).hostname), {
        message: "the office runs agents on this machine, so it may only listen on a loopback address"
      })
      .default(DEFAULT_AGENT_OFFICE_URL),
    OFFICE_DATA_DIR: z.string().min(1).optional(),
    GITHUB_APP_CLIENT_ID: z.string().min(1).optional(),
    GITHUB_APP_CLIENT_SECRET: z.string().min(1).optional(),
    CLAUDE_CODE_OAUTH_TOKEN: z.string().min(1).optional()
  },
  runtimeEnv: process.env,
  emptyStringAsUndefined: true
});
