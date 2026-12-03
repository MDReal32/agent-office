import { readFileSync } from "node:fs";

import { MCP_CONFIG_FILE } from "./const.mjs";

/**
 * The pinned Playwright MCP package from `.mcp.json`, such as `@playwright/mcp@0.0.86`, so the
 * Firefox installed here is the build that server drives.
 */
export const readMcpPackage = () => {
  const { mcpServers } = JSON.parse(readFileSync(MCP_CONFIG_FILE, "utf8"));
  const mcpPackage = mcpServers.playwright.args.find(arg => arg.startsWith("@playwright/mcp@"));
  if (!mcpPackage) {
    throw new Error(".mcp.json names no pinned @playwright/mcp package for the playwright server");
  }

  return mcpPackage;
};
