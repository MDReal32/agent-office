import { createEnv } from "@t3-oss/env-core";
import { z } from "zod";

import { isLoopbackHostname } from "./access/utils/is-loopback-hostname";

export const env = createEnv({
  server: {
    OFFICE_API_URL: z.url().refine(url => isLoopbackHostname(new URL(url).hostname), {
      message: "the office runs agents on this machine, so it may only listen on a loopback address"
    }),
    OFFICE_URL: z.url(),
    ADMIN_EMAIL: z.email().optional(),
    ADMIN_PASSWORD: z.string().min(1).optional(),
    GITHUB_APP_CLIENT_ID: z.string().min(1).optional(),
    GITHUB_APP_CLIENT_SECRET: z.string().min(1).optional(),
    CLAUDE_CODE_OAUTH_TOKEN: z.string().min(1, {
      message: "PM's session signs in with a founder's Claude subscription: run `claude setup-token` and set its token"
    })
  },
  runtimeEnv: process.env,
  emptyStringAsUndefined: true
});
