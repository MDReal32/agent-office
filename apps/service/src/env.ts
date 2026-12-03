import { isAbsolute } from "node:path";

import { createEnv } from "@t3-oss/env-core";
import { z } from "zod";

import { isLoopbackHostname } from "./access/utils/is-loopback-hostname";

export const env = createEnv({
  server: {
    OFFICE_API_URL: z.url().refine(url => isLoopbackHostname(new URL(url).hostname), {
      message: "the office runs agents on this machine, so it may only listen on a loopback address"
    }),
    OFFICE_URL: z.url(),
    OFFICE_WORKSPACE: z.string().refine(isAbsolute, {
      message: "set it to the absolute path of the workspace checkout the agents work in"
    }),
    OFFICE_DATA_DIR: z.string().min(1).optional(),
    OFFICE_ROOT_EMAIL: z.email().optional(),
    OFFICE_ROOT_PASSWORD: z.string().min(1).optional(),
    GITHUB_APP_CLIENT_ID: z.string().min(1).optional(),
    GITHUB_APP_CLIENT_SECRET: z.string().min(1).optional(),
    CLAUDE_CODE_OAUTH_TOKEN: z.string().min(1, {
      message: "the agent sessions sign in with a Claude subscription: run `claude setup-token` and set its token"
    })
  },
  runtimeEnv: process.env,
  emptyStringAsUndefined: true
});
