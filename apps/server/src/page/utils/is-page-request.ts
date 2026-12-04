import type { Request } from "express";

import { OFFICE_API_PREFIX } from "../../const";
import { PAGE_REQUEST_METHODS } from "../const";

/**
 * Whether a request is for the page rather than the API: a read of any path outside the API's prefix.
 */
export const isPageRequest = ({ method, path }: Request) =>
  PAGE_REQUEST_METHODS.has(method) && path !== `/${OFFICE_API_PREFIX}` && !path.startsWith(`/${OFFICE_API_PREFIX}/`);
