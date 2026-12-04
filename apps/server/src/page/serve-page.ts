import type { NestExpressApplication } from "@nestjs/platform-express";

import { PAGE_ENTRY_FILE } from "./const";
import { rejectForeignPageHost } from "./reject-foreign-page-host";
import { sendPageEntry } from "./send-page-entry";

/**
 * Serves the page's build beside the API, so the built office is one process on one port.
 */
export const servePage = (app: NestExpressApplication, pageDirectory: string) => {
  app.use(rejectForeignPageHost);
  app.useStaticAssets(pageDirectory, { index: PAGE_ENTRY_FILE });
  app.use(sendPageEntry(pageDirectory));
};
