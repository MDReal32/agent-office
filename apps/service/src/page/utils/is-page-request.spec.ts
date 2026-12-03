import type { Request } from "express";
import { describe, expect, it } from "vitest";

import { isPageRequest } from "./is-page-request";

const asRequest = (method: string, path: string) => ({ method, path }) as Request;

describe("isPageRequest", () => {
  it.each([
    ["GET", "/"],
    ["GET", "/assets/index.js"],
    ["HEAD", "/ooauth2/callback/github"],
    ["GET", "/api/officer"]
  ])("takes %s %s for the page", (method, path) => {
    expect(isPageRequest(asRequest(method, path))).toBe(true);
  });

  it.each([
    ["GET", "/api/office"],
    ["GET", "/api/office/v1/floor-plan"],
    ["POST", "/"],
    ["POST", "/api/office/v1/messages"]
  ])("leaves %s %s to the API", (method, path) => {
    expect(isPageRequest(asRequest(method, path))).toBe(false);
  });
});
