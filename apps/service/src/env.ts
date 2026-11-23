import { createEnv } from "@t3-oss/env-core";
import { z } from "zod";

import { isLoopbackHostname } from "./access/utils/is-loopback-hostname";

export const env = createEnv({
  server: {
    OFFICE_API_URL: z.url().refine(url => isLoopbackHostname(new URL(url).hostname), {
      message: "the office runs agents on this machine, so it may only listen on a loopback address"
    }),
    OFFICE_API_TOKEN: z.string().min(32)
  },
  runtimeEnv: process.env
});
