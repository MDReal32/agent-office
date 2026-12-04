import { z } from "zod";

import { isLoopbackHostname } from "../../access/utils/is-loopback-hostname";

export const officeUrlSchema = z.url().refine(url => isLoopbackHostname(new URL(url).hostname), {
  message: "the office runs agents on this machine, so it may only listen on a loopback address"
});
