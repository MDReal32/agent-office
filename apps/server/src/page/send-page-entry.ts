import { join } from "node:path";

import type { NextFunction, Request, Response } from "express";

import { PAGE_ENTRY_FILE } from "./const";
import { isPageRequest } from "./utils/is-page-request";

/**
 * Answers a page path that is no file, such as the GitHub callback, with `index.html`, so the page's
 * own routes load the page.
 */
export const sendPageEntry = (pageDirectory: string) => (request: Request, response: Response, next: NextFunction) => {
  if (!isPageRequest(request)) {
    next();
    return;
  }

  response.sendFile(join(pageDirectory, PAGE_ENTRY_FILE));
};
